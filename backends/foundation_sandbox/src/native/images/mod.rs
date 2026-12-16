//! The sandbox image store (feature 12).
//!
//! An image is `<cache_dir>/images/store/<key>/` with `rootfs.ext4` and
//! `manifest.json`. A tag is a file `<cache_dir>/images/tags/<name>` that holds
//! a key. A work image is a file in `<cache_dir>/images/work/` that is not an
//! image yet.
//!
//! A committed image never changes (invariant I1). A commit is atomic: the
//! store writes a temporary directory and renames it into place. A commit of a
//! key that already exists keeps the first image and removes the new work file.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use foundation_compact::rng::Rng as _;
use foundation_context::Ctx;
use foundation_nativeapis::native::vfs::NativeFs;
use futures::future::{Either, select};

use crate::native::driver_files::{files, path_exists};
use crate::native::publication::{
    FilePublication, file_error, hash_output, publication_lease, write_output,
};
use crate::shared::BoxFuture;
use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::host::{ProcessSpec, SandboxHost};
use crate::shared::images::{IMAGE_SCHEMA, ImageManifest, ImageResolver, check_arch, is_image_key};
use crate::shared::limits::ImageVerification;
use crate::shared::release_name::ReleaseGuestName;
use crate::shared::spec::{GuestArch, ImageRef};

mod verification;

/// The importer that turns a Docker image, a tar file or the Alpine archive
/// into a sandbox image (feature 13).
#[cfg(feature = "images")]
pub mod import;

/// The build file grammar and its executor (feature 14).
#[cfg(feature = "images")]
pub mod build;

/// The build file grammar (feature 14).
#[cfg(feature = "images")]
pub use crate::shared::sandboxfile;

/// The registry reference and the registry client (feature 15).
#[cfg(feature = "images")]
pub mod registry;

/// The names of `mkfs.ext4` that the store tries on this host.
const MKFS_CANDIDATES: [&str; 5] = [
    "/sbin/mkfs.ext4",
    "/usr/sbin/mkfs.ext4",
    "/opt/homebrew/opt/e2fsprogs/sbin/mkfs.ext4",
    "/usr/local/opt/e2fsprogs/sbin/mkfs.ext4",
    "/usr/bin/mkfs.ext4",
];

/// The directory of the image store below the cache directory.
const IMAGES: &str = "images";
/// The store directory name.
const STORE: &str = "store";
/// The tags directory name.
const TAGS: &str = "tags";
/// The directory of verified release tags.
const RELEASE_TAGS: &str = "release-tags";
/// The work directory name.
const WORK: &str = "work";

/// The sandbox image store.
///
/// It holds no mutable state of its own: every image is a file under the cache
/// directory. Two stores over one cache directory see the same images.
#[derive(Clone)]
pub struct ImageStore {
    ctx: Ctx,
    host: SandboxHost,
    root: PathBuf,
    cache: Option<NativeFs>,
    ready: Arc<futures::lock::Mutex<bool>>,
    #[cfg(feature = "testing")]
    verification_reads: Arc<std::sync::atomic::AtomicUsize>,
}

impl std::fmt::Debug for ImageStore {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ImageStore")
            .field("root", &self.root)
            .finish_non_exhaustive()
    }
}

impl ImageStore {
    /// Open the image store in the verified native host cache.
    ///
    /// # Errors
    /// Returns an error if the native storage binding cannot be verified.
    pub async fn open(ctx: Ctx) -> SandboxResult<Self> {
        let host = SandboxHost::from_ctx(&ctx)?;
        let pair = crate::native::storage::NativeDeploymentManager::from_ctx(&ctx)?
            .open()
            .await?;
        let cache = pair.cache_files().clone();
        let root = cache.root().join(IMAGES);
        Ok(Self::at_root(ctx, host, root, Some(cache)))
    }

    /// Create a store for an isolated image fixture.
    #[cfg(feature = "testing")]
    #[must_use]
    pub fn new(ctx: Ctx, host: SandboxHost) -> Self {
        let root = host.config.cache_dir.join(IMAGES);
        Self::at_root(ctx, host, root, None)
    }

    fn at_root(ctx: Ctx, host: SandboxHost, root: PathBuf, cache: Option<NativeFs>) -> Self {
        Self {
            ctx,
            host,
            root,
            cache,
            ready: Arc::new(futures::lock::Mutex::new(false)),
            #[cfg(feature = "testing")]
            verification_reads: Arc::default(),
        }
    }

    /// Counts full image verification reads started by this store and its clones.
    #[cfg(feature = "testing")]
    #[must_use]
    pub fn verification_reads(&self) -> usize {
        self.verification_reads
            .load(std::sync::atomic::Ordering::Relaxed)
    }

    /// Creates the cache directories and removes expired temporary outputs.
    /// # Errors
    /// Returns an error if the native filesystem or store directories are unavailable.
    pub async fn initialize(&self) -> SandboxResult<()> {
        let mut ready = self.ready.lock().await;
        if *ready {
            return Ok(());
        }
        let files = self.cache_files()?;
        for directory in [STORE, TAGS, RELEASE_TAGS, WORK] {
            let path = self.root.join(directory);
            files
                .create_directory_tree_async(self.cache_path(&path).to_owned(), 0o755)
                .await
                .map_err(|error| file_error("create the image store", &path, error))?;
        }
        self.sweep_work(&files).await;
        *ready = true;
        Ok(())
    }

    fn store_dir(&self) -> PathBuf {
        self.root.join(STORE)
    }

    fn cache_dir(&self) -> &Path {
        self.root
            .parent()
            .expect("the image store has a cache root")
    }

    fn cache_files(&self) -> SandboxResult<NativeFs> {
        if let Some(cache) = &self.cache {
            return Ok(cache.clone());
        }
        #[cfg(feature = "testing")]
        {
            Ok(files(&self.ctx)?.as_ref().clone())
        }
        #[cfg(not(feature = "testing"))]
        {
            Err(SandboxError::HostNotConfigured.into())
        }
    }

    fn cache_path<'a>(&self, path: &'a Path) -> &'a Path {
        match &self.cache {
            Some(cache) => path
                .strip_prefix(cache.root())
                .expect("an image cache path"),
            None => path,
        }
    }

    fn tags_dir(&self) -> PathBuf {
        self.root.join(TAGS)
    }

    fn release_tag(&self, name: ReleaseGuestName<'_>) -> PathBuf {
        self.root
            .join(RELEASE_TAGS)
            .join(format!("{}={}", name.distribution(), name.version()))
    }

    fn work_dir(&self) -> PathBuf {
        self.root.join(WORK)
    }

    /// The limits of this store.
    fn limits(&self) -> &crate::shared::limits::ImageLimits {
        &self.host.config.image_limits
    }

    /// The configured or discovered `mkfs.ext4` program.
    async fn mkfs_path(&self, files: &NativeFs) -> SandboxResult<PathBuf> {
        // An explicit path is the only choice: a caller that sets
        // `EWE_MKFS_EXT4` gets that program or the error.
        if let Some(path) = &self.host.config.mkfs_ext4_path {
            if path_exists(files, path).await {
                return Ok(path.clone());
            }
            return Err(missing_mkfs());
        }
        for candidate in MKFS_CANDIDATES {
            let path = PathBuf::from(candidate);
            if path_exists(files, &path).await {
                return Ok(path);
            }
        }
        // The host boundary may search `PATH`: the program list above covers
        // the usual system and Homebrew locations, and `PATH` covers the rest.
        if let Some(search) = std::env::var_os("PATH") {
            for directory in std::env::split_paths(&search) {
                let path = directory.join("mkfs.ext4");
                if files.stat_path_async(path.clone()).await.is_ok_and(|meta| {
                    matches!(
                        meta.file_type,
                        foundation_nativeapis::shared::vfs::VfsFileType::Regular
                    )
                }) {
                    return Ok(path);
                }
            }
        }
        Err(missing_mkfs())
    }

    /// Makes one new sparse ext4 work image.
    ///
    /// `size_mib = 0` uses `ImageLimits::default_size_mib`.
    ///
    /// # Errors
    /// [`SandboxError::BinaryNotFound`] when `mkfs.ext4` is absent, and
    /// [`SandboxError::Io`] with the program output tail when it fails.
    pub async fn create_blank(&self, size_mib: u32) -> SandboxResult<PathBuf> {
        self.create_work_image(size_mib, None).await
    }

    /// Reserves a private path for a diskimage build.
    #[cfg(feature = "images")]
    pub(crate) async fn create_builder_output(
        &self,
    ) -> SandboxResult<(
        PathBuf,
        foundation_nativeapis::native::vfs::native_fs::NativeStagingDirectory,
    )> {
        self.initialize().await?;
        let directory = self.work_dir().join(format!("{}.run", self.random_name()?));
        let stage = self
            .cache_files()?
            .create_staging_directory_async(self.cache_path(&directory).to_owned(), 0o700)
            .await
            .map_err(|error| {
                file_error("reserve a private image build directory", &directory, error)
            })?;
        Ok((directory.join("rootfs.ext4"), stage))
    }

    /// Creates and commits an ext4 image from a host directory.
    ///
    /// The formatter copies the directory into the image without mounting it.
    /// A size of zero calculates the capacity from the directory contents.
    ///
    /// # Errors
    /// Returns an error when the directory, formatter, or image store fails.
    pub async fn create_from_directory(
        &self,
        root: &Path,
        size_mib: u32,
        tag: Option<&str>,
    ) -> SandboxResult<ImageRef> {
        let files = files(&self.ctx)?;
        let is_directory = if size_mib == 0 {
            files
                .inspect_path_async(root.to_owned())
                .await
                .map(|metadata| metadata.is_dir())
        } else {
            files
                .stat_path_async(root.to_owned())
                .await
                .map(|metadata| {
                    matches!(
                        metadata.file_type,
                        foundation_nativeapis::shared::vfs::VfsFileType::Directory
                    )
                })
        }
        .map_err(|error| file_error("inspect the image root", root, error))?;
        if !is_directory {
            return Err(SandboxError::InvalidSpec {
                field: "root directory".to_string(),
                reason: format!("{} is not a directory", root.display()),
            }
            .into());
        }
        let root = files
            .canonicalize_path_async(root.to_owned())
            .await
            .map_err(|error| file_error("resolve the image root", root, error))?;
        let work = self.create_work_image(size_mib, Some(&root)).await?;
        let mut manifest = ImageManifest::new(String::new(), GuestArch::host(), String::new(), 0);
        manifest.source = format!("directory:{}", root.display());
        match self.commit(work.clone(), manifest, tag).await {
            Ok(image) => Ok(image),
            Err(error) => {
                remove_work_file(&files, &work).await;
                Err(error)
            }
        }
    }

    /// Estimate formatter capacity from the directory without opening its files.
    async fn automatic_size_mib(&self, root: &Path) -> SandboxResult<u32> {
        // The estimate budgets full 4 KiB data blocks, the usual 16 KiB
        // inode ratio, and space for the ext4 journal and block tables.
        const BLOCK_BYTES: u64 = 4 * 1024;
        const INODE_RATIO: u64 = 16 * 1024;
        const MIB: u64 = 1024 * 1024;
        let limits = self.limits();
        let maximum = u64::from(limits.default_size_mib) * MIB;
        let capacity_error = || SandboxError::InvalidSpec {
            field: "image disk size".into(),
            reason: format!(
                "automatic sizing exceeds the {} MiB image limit",
                limits.default_size_mib
            ),
        };
        let relative_root = PathBuf::from("/");
        let files = files(&self.ctx)?;
        let metadata = files
            .inspect_path_async(root.to_owned())
            .await
            .map_err(|error| file_error("inspect the image root for sizing", root, error))?;
        if !metadata.is_dir() {
            return Err(SandboxError::InvalidSpec {
                field: "image root".into(),
                reason: "automatic sizing requires a directory rather than a symbolic link".into(),
            }
            .into());
        }
        let files = files
            .scope_directory_async(root.to_owned())
            .await
            .map_err(|error| file_error("open the image root for sizing", root, error))?;
        let mut directories = vec![
            files
                .stream_paths_async(relative_root)
                .await
                .map_err(|error| file_error("list the image root", root, error))?,
        ];
        let mut bytes = limits
            .auto_reserve_bytes
            .checked_add(4 * MIB)
            .ok_or_else(capacity_error)?;
        let mut entries_remaining = self.host.config.artifact_limits.max_entries;
        while let Some(directory) = directories.last_mut() {
            let Some(path) = directory
                .next_path_async()
                .await
                .map_err(|error| file_error("list the image root", root, error))?
            else {
                directories.pop();
                continue;
            };
            entries_remaining = entries_remaining
                .checked_sub(1)
                .ok_or_else(|| SandboxError::InvalidSpec {
                    field: "image root".into(),
                    reason: "the directory exceeds the configured entry limit".into(),
                })?;
            let metadata = files
                .inspect_path_async(path.clone())
                .await
                .map_err(|error| file_error("inspect an image root entry", &path, error))?;
            let size = if metadata.is_file() || metadata.is_symlink() {
                metadata.len()
            } else {
                0
            };
            bytes = size
                .div_ceil(BLOCK_BYTES)
                .checked_mul(BLOCK_BYTES)
                .and_then(|allocated| bytes.checked_add(allocated))
                .and_then(|total| total.checked_add(INODE_RATIO))
                .filter(|total| *total <= maximum)
                .ok_or_else(capacity_error)?;
            if metadata.is_dir() {
                directories.push(
                    files
                        .stream_paths_async(path.clone())
                        .await
                        .map_err(|error| file_error("list an image root directory", &path, error))?,
                );
            }
        }

        let capacity = bytes
            .checked_add(bytes.div_ceil(16))
            .filter(|total| *total <= maximum)
            .ok_or_else(capacity_error)?;
        u32::try_from(capacity.div_ceil(MIB)).map_err(|_| capacity_error().into())
    }

    async fn create_work_image(
        &self,
        size_mib: u32,
        root: Option<&Path>,
    ) -> SandboxResult<PathBuf> {
        self.create_work_image_in(size_mib, root, None).await
    }

    async fn create_work_image_in(
        &self,
        size_mib: u32,
        root: Option<&Path>,
        private_directory: Option<&Path>,
    ) -> SandboxResult<PathBuf> {
        let automatic_directory = size_mib == 0 && root.is_some();
        let size_mib = match (size_mib, root) {
            (0, Some(root)) => self.automatic_size_mib(root).await?,
            (0, None) => self.limits().default_size_mib,
            (size, _) => size,
        };
        let files = files(&self.ctx)?;
        self.initialize().await?;
        let mkfs = self.mkfs_path(&files).await?;
        let (path, mode) = match private_directory {
            Some(directory) => (directory.join("rootfs.ext4"), 0o600),
            None => (
                self.work_dir()
                    .join(format!("{}.ext4", self.random_name()?)),
                0o644,
            ),
        };
        // Make the file before the program runs. `mkfs.ext4` writes only
        // metadata, so the file stays sparse.
        drop(
            self.cache_files()?
                .replace_path_async(self.cache_path(&path).to_owned(), mode)
                .await
                .map_err(|error| file_error("create the work image", &path, error))?,
        );
        let output = async {
            self.run_mkfs(&mkfs, &path, size_mib, root).await?;
            if automatic_directory {
                self.verify_formatter_reserve(&path).await?;
            }
            Ok(())
        }
        .await;
        match output {
            Ok(()) => Ok(path),
            Err(error) => {
                remove_work_file(&files, &path).await;
                Err(error)
            }
        }
    }

    async fn verify_formatter_reserve(&self, path: &Path) -> SandboxResult<()> {
        // Read through the high free-block count in the ext4 superblock.
        const SUPERBLOCK: usize = 1024;
        const END: usize = SUPERBLOCK + 0x15c;
        let metadata = self.cache_files()?
            .read_file_prefix_async(self.cache_path(path).to_owned(), END as u64)
            .await
            .map_err(|error| file_error("read the formatted image capacity", path, error))?;
        let invalid_metadata = || {
            file_error(
                "verify the formatted image capacity",
                path,
                "invalid ext4 free-space metadata",
            )
        };
        let superblock = metadata.get(SUPERBLOCK..END).ok_or_else(invalid_metadata)?;
        if superblock[0x38..0x3a] != [0x53, 0xef] {
            return Err(invalid_metadata().into());
        }
        let word = |offset| {
            let mut bytes = [0; 4];
            bytes.copy_from_slice(&superblock[offset..offset + 4]);
            u32::from_le_bytes(bytes)
        };
        let block_shift = word(0x18);
        if block_shift > 6 {
            return Err(invalid_metadata().into());
        }
        let high_blocks = if word(0x60) & 0x80 == 0 {
            0
        } else {
            word(0x158)
        };
        let free_blocks = (u64::from(high_blocks) << 32) | u64::from(word(0x0c));
        let free_bytes = free_blocks
            .checked_mul(1024 << block_shift)
            .ok_or_else(invalid_metadata)?;
        let free_inodes = word(0x10);
        let reserve = self.limits().auto_reserve_bytes;
        if free_bytes < reserve || free_inodes == 0 {
            return Err(SandboxError::InvalidSpec {
                field: "image disk size".into(),
                reason: format!(
                    "the formatted image has {free_bytes} free bytes and {free_inodes} free inodes; require {reserve} free bytes and at least one free inode"
                ),
            }
            .into());
        }
        Ok(())
    }

    async fn run_mkfs(
        &self,
        mkfs: &Path,
        path: &Path,
        size_mib: u32,
        root: Option<&Path>,
    ) -> SandboxResult<()> {
        let dir = self.work_dir().join(format!("{}.run", self.random_name()?));
        let files = files(&self.ctx)?;
        let _stage = files
            .create_staging_directory_async(dir.clone(), 0o700)
            .await
            .map_err(|error| file_error("create the formatter folder", &dir, error))?;
        let stdout = dir.join("stdout");
        let stderr = dir.join("stderr");
        let mut args = ["-q", "-F", "-m", "0", "-E", "root_owner=0:0"]
            .map(ToString::to_string)
            .to_vec();
        if let Some(root) = root {
            args.push("-d".to_string());
            args.push(root.display().to_string());
        }
        args.push(path.display().to_string());
        args.push(format!("{size_mib}M"));
        let spec = ProcessSpec {
            program: mkfs.to_path_buf(),
            args,
            env: Vec::new(),
            cwd: dir.clone(),
            stdout: stdout.clone(),
            stderr: stderr.clone(),
            kill_with_parent: true,
            extra_fds: Vec::new(),
        };
        let child = self.host.processes.spawn(spec).await?;
        let deadline = self.ctx.clock().now() + self.limits().format_timeout;
        let mut tail = Vec::new();
        let exit = {
            let timer = self.ctx.require_env().ok().and_then(|env| env.timer());
            match timer {
                Some(timer) => {
                    match select(child.wait(), timer.sleep_until(self.ctx.clone(), deadline)).await
                    {
                        Either::Left((exit, _)) => exit?,
                        Either::Right(_) => {
                            let _ = child.signal(libc::SIGKILL);
                            let _ = child.wait().await;
                            return Err(SandboxError::Io {
                                op: "run mkfs.ext4".to_string(),
                                message: "mkfs.ext4 did not finish before the deadline".to_string(),
                            }
                            .into());
                        }
                    }
                }
                None => child.wait().await?,
            }
        };
        for log in [stdout, stderr] {
            tail.extend(
                files
                    .read_file_tail_async(log, 4096)
                    .await
                    .unwrap_or_default(),
            );
        }
        if exit.code == Some(0) {
            Ok(())
        } else {
            Err(SandboxError::Io {
                op: "run mkfs.ext4".to_string(),
                message: format!(
                    "{} exited with {:?}: {}",
                    mkfs.display(),
                    exit.code.or(exit.signal),
                    String::from_utf8_lossy(&tail).trim()
                ),
            }
            .into())
        }
    }

    /// Copies an image or a work image to a new work image.
    ///
    /// # Errors
    /// [`SandboxError::Io`] when the source cannot be read or the copy fails.
    pub async fn snapshot(&self, source: &Path) -> SandboxResult<PathBuf> {
        let files = files(&self.ctx)?;
        self.initialize().await?;
        if !path_exists(&files, source).await {
            return Err(SandboxError::NotFound {
                what: source.display().to_string(),
            }
            .into());
        }
        let path = self
            .work_dir()
            .join(format!("{}.ext4", self.random_name()?));
        files
            .clone_path_async(source.to_owned(), path.clone())
            .await
            .map_err(|error| file_error("copy the work image", &path, error))?;
        Ok(path)
    }

    /// Moves a work image into the store and writes its manifest.
    ///
    /// A key that exists keeps the first image: the store removes `work` and
    /// returns the existing reference, so a commit is idempotent.
    ///
    /// # Errors
    /// [`SandboxError::Io`] when a file cannot be read, hashed or moved.
    pub async fn commit(
        &self,
        work: PathBuf,
        manifest: ImageManifest,
        tag: Option<&str>,
    ) -> SandboxResult<ImageRef> {
        let (sha256, size) = hash_output(files(&self.ctx)?.as_ref(), &work).await?;
        let key: String = sha256[..32].to_string();
        self.commit_as(&work, manifest, tag, key, sha256, size)
            .await
    }

    /// Moves a work image into the store under the content-derived key `key`.
    ///
    /// The importer computes this key from the source identity, so a second
    /// import of the same source finds the image before it exports or
    /// unpacks anything (feature 13, invariant I3). The manifest keeps the
    /// SHA-256 and the size of the work file.
    ///
    /// # Errors
    /// [`SandboxError::InvalidSpec`] when `key` is not a 32-character key, and
    /// [`SandboxError::Io`] when a file cannot be read, hashed or moved.
    pub async fn commit_keyed(
        &self,
        work: PathBuf,
        manifest: ImageManifest,
        tag: Option<&str>,
        key: String,
    ) -> SandboxResult<ImageRef> {
        if !is_image_key(&key) {
            return Err(SandboxError::InvalidSpec {
                field: "image".to_string(),
                reason: format!("an image key is 32 lower-case hexadecimal characters: {key}"),
            }
            .into());
        }
        let (sha256, size) = hash_output(files(&self.ctx)?.as_ref(), &work).await?;
        self.commit_as(&work, manifest, tag, key, sha256, size)
            .await
    }

    /// The common body of [`Self::commit`] and [`Self::commit_keyed`].
    async fn commit_as(
        &self,
        work: &Path,
        mut manifest: ImageManifest,
        tag: Option<&str>,
        key: String,
        sha256: String,
        size: u64,
    ) -> SandboxResult<ImageRef> {
        manifest.schema = IMAGE_SCHEMA;
        manifest.key.clone_from(&key);
        manifest.rootfs_sha256 = sha256;
        manifest.rootfs_size = size;
        if manifest.created_unix_ms == 0 {
            manifest.created_unix_ms = created_unix_ms(&self.ctx);
        }

        let files = files(&self.ctx)?;
        self.initialize().await?;
        let store = self.store_dir().join(&key);
        if path_exists(&files, &store.join("manifest.json")).await {
            remove_work_file(&files, work).await;
        } else if let Err(error) = self.publish_image(&files, work, store, &manifest).await {
            remove_work_file(&files, work).await;
            return Err(error);
        }
        if let Some(tag) = tag {
            self.write_tag(tag, &key).await?;
            Ok(ImageRef::Tag(tag.to_string()))
        } else {
            Ok(ImageRef::Key(key))
        }
    }

    async fn publish_image(
        &self,
        files: &NativeFs,
        work: &Path,
        store: PathBuf,
        manifest: &ImageManifest,
    ) -> SandboxResult<()> {
        let temporary =
            self.store_dir()
                .join(format!("{}.tmp-{}", manifest.key, self.random_name()?));
        let cache = self.cache_files()?;
        let relative = self.cache_path(&temporary);
        let stage = cache
            .create_staging_directory_async(relative.to_owned(), 0o755)
            .await
            .map_err(|error| file_error("stage the image", &temporary, error))?;
        let staged_files = cache.with_staging_lifetime(&stage);
        let json = serde_json::to_vec_pretty(manifest).map_err(|error| SandboxError::Io {
            op: "encode the image manifest".to_string(),
            message: error.to_string(),
        })?;
        write_output(&staged_files, &relative.join("manifest.json"), json).await?;
        let moved = if work.starts_with(self.cache_dir()) {
            staged_files
                .rename_entry_async(
                    self.cache_path(work).to_owned(),
                    relative.join("rootfs.ext4"),
                )
                .await
        } else {
            files
                .with_staging_lifetime(&stage)
                .rename_entry_async(work.to_owned(), temporary.join("rootfs.ext4"))
                .await
        };
        moved.map_err(|error| file_error("stage the image disk", work, error))?;
        if let Err(error) = staged_files
            .publish_staging_directory_async(&stage, self.cache_path(&store).to_owned())
            .await
        {
            if !path_exists(&cache, self.cache_path(&store.join("manifest.json"))).await {
                return Err(file_error("publish the image", &store, error).into());
            }
        }
        Ok(())
    }

    /// The manifest of the image `key`, when the store has it.
    ///
    /// The importer uses it for the cache check before it exports the source
    /// (feature 13, invariant I3).
    pub async fn manifest_of(&self, key: &str) -> Option<ImageManifest> {
        if !is_image_key(key) {
            return None;
        }
        let store = self.store_dir().join(key);
        let files = self.cache_files().ok()?;
        read_manifest(&files, self.cache_path(&store)).await.ok()
    }

    /// Points `tag` at the existing image `key`.
    ///
    /// # Errors
    /// [`SandboxError::NotFound`] when the store has no image `key`, and
    /// [`SandboxError::InvalidSpec`] when `tag` is not a plain file name.
    pub async fn set_tag(&self, key: &str, tag: &str) -> SandboxResult<()> {
        let files = self.cache_files()?;
        if !is_image_key(key)
            || !path_exists(&files, self.cache_path(&self.store_dir().join(key))).await
        {
            return Err(SandboxError::NotFound {
                what: format!("image key {key}"),
            }
            .into());
        }
        self.write_tag(tag, key).await
    }

    /// Checks if the reference names an image in this store.
    pub async fn has(&self, image: &ImageRef) -> bool {
        let (Ok(files), Ok(key)) = (self.cache_files(), self.key_of(image).await) else {
            return false;
        };
        path_exists(&files, self.cache_path(&self.store_dir().join(key))).await
    }

    /// Resolves one reference to its root file and manifest.
    ///
    /// # Errors
    /// [`SandboxError::NotFound`] for an unknown tag or key, and
    /// [`SandboxError::Io`] when a file cannot be read or parsed.
    pub async fn resolve(&self, image: &ImageRef) -> SandboxResult<(PathBuf, ImageManifest)> {
        let (disk, manifest) = self.resolve_entry(image).await?;
        let mode = self.limits().verification;
        if mode != ImageVerification::Manual {
            self.verify_disk(&disk, &manifest, mode).await?;
        }
        Ok((disk, manifest))
    }

    /// Verifies the complete disk independently of the selected policy.
    ///
    /// # Errors
    /// Returns an error if the disk is missing, changes, or fails its integrity check.
    pub async fn verify(&self, image: &ImageRef) -> SandboxResult<()> {
        let (disk, manifest) = self.resolve_entry(image).await?;
        self.verify_disk(&disk, &manifest, ImageVerification::Always)
            .await
    }

    async fn resolve_entry(&self, image: &ImageRef) -> SandboxResult<(PathBuf, ImageManifest)> {
        let key = self.key_of(image).await?;
        let files = self.cache_files()?;
        let store = self.store_dir().join(&key);
        let path = self.cache_path(&store);
        if !path_exists(&files, path).await {
            return Err(SandboxError::NotFound {
                what: image_name(image),
            }
            .into());
        }
        let manifest = read_manifest(&files, path).await?;
        manifest.check_schema()?;
        check_arch(&manifest)?;
        Ok((store.join("rootfs.ext4"), manifest))
    }

    #[cfg(all(feature = "installer-runtime", feature = "images"))]
    pub(crate) async fn prepare_release_image(
        &self,
        artifact: &Path,
        manifest: ImageManifest,
        name: ReleaseGuestName<'_>,
    ) -> SandboxResult<(PathBuf, String)> {
        manifest.check_schema()?;
        check_arch(&manifest)?;
        let files = files(&self.ctx)?;
        let (digest, size) = hash_output(&files, artifact).await?;
        if digest != manifest.rootfs_sha256 || size != manifest.rootfs_size {
            return Err(SandboxError::ArtifactHashMismatch {
                expected: manifest.rootfs_sha256.clone(),
                actual: digest,
            }
            .into());
        }
        let header = files
            .read_file_prefix_async(artifact.to_owned(), 1082)
            .await
            .map_err(|error| file_error("read the guest image header", artifact, error))?;
        if header.len() != 1082 || !header.ends_with(&[0x53, 0xef]) {
            return Err(SandboxError::InvalidSpec {
                field: "release guest".into(),
                reason: "the file has no ext4 superblock".into(),
            }
            .into());
        }
        let key = digest[..32].to_string();
        let existing = self.store_dir().join(&key).join("rootfs.ext4");
        if path_exists(&files, &existing).await {
            let (hash, bytes) = hash_output(&files, &existing).await?;
            if hash != digest || bytes != size {
                return Err(SandboxError::ArtifactHashMismatch {
                    expected: digest,
                    actual: hash,
                }
                .into());
            }
        }
        let reference = self
            .commit_keyed(artifact.to_owned(), manifest, None, key)
            .await?;
        let ImageRef::Key(key) = reference else {
            return Err(SandboxError::InvalidSpec {
                field: "release guest".into(),
                reason: "the installed image has no content key".into(),
            }
            .into());
        };
        Ok((self.release_tag(name), key))
    }

    /// Exports a committed image as a guest disk, manifest, and checksum.
    ///
    /// # Errors
    /// Reports a missing image, unverified disk, or failed publication.
    pub async fn export_portable(
        &self,
        image: &ImageRef,
        directory: &Path,
    ) -> SandboxResult<ImageManifest> {
        let (source, manifest) = self.resolve_entry(image).await?;
        let files = crate::native::driver_files::files(&self.ctx)?;
        files
            .create_directory_tree_async(directory.to_path_buf(), 0o755)
            .await
            .map_err(|error| file_error("create the guest output directory", directory, error))?;
        let lease = publication_lease(&files, &directory.join(".guest-export.guard")).await?;
        let mut publication = FilePublication::new(files, vec![lease], |path| {
            let mut name = path.as_os_str().to_os_string();
            name.push(format!(".tmp-{}", self.random_name()?));
            Ok(PathBuf::from(name))
        });
        let disk = directory.join("guest.ext4");
        let expected = &manifest;
        publication
            .prepare(disk, |files, staged| async move {
                files
                    .clone_path_async(source, staged.clone())
                    .await
                    .map_err(|error| file_error("stage the exported guest", &staged, error))?;
                let header = files
                    .read_file_prefix_async(staged.clone(), 1082)
                    .await
                    .map_err(|error| {
                        file_error("read the exported guest header", &staged, error)
                    })?;
                if !header.ends_with(&[0x53, 0xef]) || header.len() < 1082 {
                    return Err(SandboxError::InvalidSpec {
                        field: "guest disk".into(),
                        reason: "the image does not have an ext4 superblock".into(),
                    }
                    .into());
                }
                let (hash, size) = hash_output(&files, &staged).await?;
                if size != expected.rootfs_size {
                    return Err(SandboxError::InvalidSpec {
                        field: "guest disk size".into(),
                        reason: format!("expected {} bytes, received {size}", expected.rootfs_size),
                    }
                    .into());
                }
                if hash != expected.rootfs_sha256 {
                    return Err(SandboxError::ArtifactHashMismatch {
                        expected: expected.rootfs_sha256.clone(),
                        actual: hash,
                    }
                    .into());
                }
                Ok(())
            })
            .await?;
        let record = serde_json::to_vec_pretty(&manifest).map_err(|error| SandboxError::Io {
            op: "encode the guest build record".into(),
            message: error.to_string(),
        })?;
        publication
            .prepare(directory.join("guest.json"), |files, stage| async move {
                write_output(&files, &stage, record).await
            })
            .await?;
        let sums = format!("{}  guest.ext4\n", manifest.rootfs_sha256);
        publication
            .prepare(directory.join("guest.sha256"), |files, stage| async move {
                write_output(&files, &stage, sums.into_bytes()).await
            })
            .await?;
        publication.commit().await?;
        Ok(manifest)
    }

    /// Every committed image, in directory order.
    ///
    /// A directory without a manifest, such as a temporary directory of a
    /// commit that a crash cut short, is skipped.
    ///
    /// # Errors
    /// [`SandboxError::Io`] when the store cannot be listed.
    pub async fn list(&self) -> SandboxResult<Vec<ImageManifest>> {
        let mut manifests = Vec::new();
        let files = self.cache_files()?;
        for entry in list_cache_paths(&files, self.cache_path(&self.store_dir()).to_owned()).await?
        {
            if !is_image_key(
                entry
                    .file_name()
                    .and_then(std::ffi::OsStr::to_str)
                    .unwrap_or_default(),
            ) {
                continue;
            }
            if let Ok(manifest) = read_manifest(&files, &entry).await {
                manifests.push(manifest);
            }
        }
        manifests.sort_by(|left, right| left.key.cmp(&right.key));
        Ok(manifests)
    }

    /// Removes one image and every tag that names it.
    ///
    /// # Errors
    /// [`SandboxError::NotFound`] for an unknown reference, and
    /// [`SandboxError::Io`] when a file cannot be removed.
    pub async fn remove(&self, image: &ImageRef) -> SandboxResult<()> {
        let key = self.key_of(image).await?;
        let files = self.cache_files()?;
        let store = self.cache_path(&self.store_dir().join(&key)).to_owned();
        if !path_exists(&files, &store).await {
            return Err(SandboxError::NotFound {
                what: image_name(image),
            }
            .into());
        }
        files
            .remove_directory_tree_async(store.clone())
            .await
            .map_err(|error| file_error("remove the image", &store, error))?;
        for directory in [self.tags_dir(), self.root.join(RELEASE_TAGS)] {
            for tag in list_cache_paths(&files, self.cache_path(&directory).to_owned()).await? {
                let names_key = files
                    .read_file_prefix_async(tag.clone(), 64)
                    .await
                    .is_ok_and(|body| body == key.as_bytes());
                if names_key {
                    files
                        .remove_file_entry_async(tag.clone())
                        .await
                        .map_err(|error| file_error("remove the image tag", &tag, error))?;
                }
            }
        }
        Ok(())
    }

    /// The resolution of one reference, without the arch check.
    async fn key_of(&self, image: &ImageRef) -> SandboxResult<String> {
        match image {
            ImageRef::Key(key) => {
                if is_image_key(key) {
                    Ok(key.clone())
                } else {
                    Err(SandboxError::InvalidSpec {
                        field: "image".to_string(),
                        reason: format!(
                            "an image key is 32 lower-case hexadecimal characters: {key}"
                        ),
                    }
                    .into())
                }
            }
            ImageRef::Tag(name) => {
                let path = if let Some(release) = ReleaseGuestName::parse(name) {
                    self.release_tag(release)
                } else if valid_tag(name) {
                    self.tags_dir().join(name)
                } else {
                    return Err(SandboxError::InvalidSpec {
                        field: "image".to_string(),
                        reason: format!(
                            "use a plain local tag or a versioned release name: {name}"
                        ),
                    }
                    .into());
                };
                let body = self
                    .cache_files()?
                    .read_file_prefix_async(self.cache_path(&path).to_owned(), 64)
                    .await
                    .map_err(|_| SandboxError::NotFound {
                        what: format!("image tag {name}"),
                    })?;
                let key = String::from_utf8_lossy(&body).trim().to_string();
                if is_image_key(&key) {
                    Ok(key)
                } else {
                    Err(SandboxError::Io {
                        op: "read an image tag".to_string(),
                        message: format!("the tag {name} does not name a key"),
                    }
                    .into())
                }
            }
        }
    }

    /// Writes one tag through a temporary file and a rename.
    async fn write_tag(&self, name: &str, key: &str) -> SandboxResult<()> {
        if !valid_tag(name) {
            return Err(SandboxError::InvalidSpec {
                field: "tag".to_string(),
                reason: format!("a tag is a plain file name: {name}"),
            }
            .into());
        }
        let files = self.cache_files()?;
        let directory = self.cache_path(&self.tags_dir()).to_owned();
        let target = directory.join(name);
        files
            .create_directory_tree_async(directory.clone(), 0o755)
            .await
            .map_err(|error| file_error("create image tags", &target, error))?;
        let temporary = directory.join(format!(".{name}.tmp-{}", self.random_name()?));
        let stage = files
            .create_staging_directory_async(temporary.clone(), 0o700)
            .await
            .map_err(|error| file_error("stage the image tag", &target, error))?;
        let staged_files = files.with_staging_lifetime(&stage);
        let record = temporary.join("tag");
        write_output(&staged_files, &record, key.as_bytes().to_vec()).await?;
        staged_files
            .rename_entry_async(record, target.clone())
            .await
            .map_err(|error| file_error("publish the image tag", &target, error).into())
    }

    /// A fresh random name for one file below the store.
    fn random_name(&self) -> SandboxResult<String> {
        let rng = self.ctx.rng();
        let mut rng = rng.lock().map_err(|_| SandboxError::Io {
            op: "name an image file".to_string(),
            message: "the random number generator lock is poisoned".to_string(),
        })?;
        Ok(format!("{:016x}", rng.next_u64()))
    }

    /// Removes the work images and temporary directories that are too old.
    async fn sweep_work(&self, files: &NativeFs) {
        let max_age = self.limits().work_max_age;
        let now = self.ctx.clock().wall_now();
        for (directory, work) in [(self.work_dir(), true), (self.store_dir(), false)] {
            let Ok(entries) = list_cache_paths(files, self.cache_path(&directory).to_owned()).await
            else {
                continue;
            };
            for entry in entries {
                if !is_work_entry(&entry, work) {
                    continue;
                }
                let Ok(metadata) = files.inspect_path_async(entry.clone()).await else {
                    continue;
                };
                let Some(age) = metadata
                    .modified()
                    .ok()
                    .and_then(|time| now.duration_since(time).ok())
                else {
                    continue;
                };
                if age < max_age {
                    continue;
                }
                if metadata.is_dir() {
                    if let Err(error) = files.remove_directory_tree_async(entry.clone()).await {
                        tracing::debug!(%error, path = %entry.display(), "cannot clear the image work directory");
                    }
                } else if metadata.is_file() {
                    remove_work_file(files, &entry).await;
                }
            }
        }
    }
}

impl ImageResolver for ImageStore {
    fn resolve<'a>(
        &'a self,
        image: &'a ImageRef,
    ) -> BoxFuture<'a, SandboxResult<(PathBuf, ImageManifest)>> {
        Box::pin(async move { ImageStore::resolve(self, image).await })
    }
}

/// Reads and parses the manifest of one image directory.
async fn read_manifest(files: &NativeFs, store: &Path) -> SandboxResult<ImageManifest> {
    let path = store.join("manifest.json");
    let body = files
        .read_file_prefix_async(path.clone(), 1024 * 1024)
        .await
        .map_err(|error| file_error("read the image manifest", &path, error))?;
    serde_json::from_slice(&body).map_err(|error| {
        SandboxError::Io {
            op: "read an image manifest".to_string(),
            message: format!("{}: {error}", path.display()),
        }
        .into()
    })
}

/// The error of a host without `mkfs.ext4`.
fn missing_mkfs() -> foundation_errstacks::ErrorTrace<SandboxError> {
    // The error carries the program name, so the host name carries the hint
    // that a macOS host needs.
    let name = if cfg!(target_os = "macos") {
        "mkfs.ext4 (brew install e2fsprogs)".to_string()
    } else {
        "mkfs.ext4".to_string()
    };
    SandboxError::BinaryNotFound { name }.into()
}

/// Whether a tag is a plain file name that stays in the tags directory.
fn valid_tag(name: &str) -> bool {
    !name.is_empty() && name != "." && name != ".." && !name.contains('/') && !name.contains('\0')
}

/// The human name of one reference.
fn image_name(image: &ImageRef) -> String {
    match image {
        ImageRef::Tag(name) => format!("image tag {name}"),
        ImageRef::Key(key) => format!("image key {key}"),
    }
}

/// Checks whether an entry has an image-cache work name.
fn is_work_entry(path: &Path, in_work_dir: bool) -> bool {
    let Some(name) = path.file_name().and_then(std::ffi::OsStr::to_str) else {
        return false;
    };
    if in_work_dir {
        return name.split_once('.').is_some_and(|(prefix, suffix)| {
            is_work_suffix(prefix) && matches!(suffix, "ext4" | "run")
        });
    }
    name.split_once(".tmp-")
        .is_some_and(|(key, suffix)| is_image_key(key) && is_work_suffix(suffix))
}

fn is_work_suffix(value: &str) -> bool {
    value.len() == 16 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

async fn list_cache_paths(files: &NativeFs, path: PathBuf) -> SandboxResult<Vec<PathBuf>> {
    use foundation_nativeapis::shared::vfs::VfsError;

    match files.list_paths_async(path.clone()).await {
        Ok(entries) => Ok(entries),
        Err(error)
            if matches!(error.current_context(),
            VfsError::Io { source } if source.kind() == std::io::ErrorKind::NotFound) =>
        {
            Ok(Vec::new())
        }
        Err(error) => Err(file_error("list the image cache", &path, error).into()),
    }
}

async fn remove_work_file(files: &NativeFs, path: &Path) {
    if let Err(error) = files.remove_file_entry_async(path.to_owned()).await {
        tracing::debug!(%error, path = %path.display(), "cannot remove the image work file");
    }
}

/// The creation time of a manifest as Unix milliseconds.
fn created_unix_ms(ctx: &Ctx) -> u64 {
    let wall = ctx.clock().wall_now();
    wall.duration_since(foundation_compact::SystemTime::UNIX_EPOCH)
        .map_or(0, |duration| {
            u64::try_from(duration.as_millis()).unwrap_or(u64::MAX)
        })
}
