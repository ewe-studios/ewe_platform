//! The step cache of a `Sandboxfile` build (feature 14, section 6.2).
//!
//! A step is a cache hit when its `<key>.json` exists and the snapshot that the
//! record names exists. The snapshot of a changing step is
//! `<cache_dir>/images/steps/<key>.ext4`; a metadata-only step names the
//! snapshot of the step before it.
//!
//! The cache publishes a complete snapshot with a hard link. When the cache passes
//! [`BuildLimits::cache_max_bytes`], the builder removes snapshots by oldest
//! use, and never one that the running build named.

use std::collections::HashSet;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use foundation_compact::rng::Rng as _;
use foundation_context::Ctx;
use foundation_nativeapis::native::vfs::NativeFs;
use serde::{Deserialize, Serialize};

use crate::native::driver_files::path_exists;
use crate::native::publication::{file_error, write_output};
use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::limits::BuildLimits;

use super::BuildMetadata;

/// The metadata and snapshot that one stored step key names.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StepRecord {
    /// The canonical text of the step.
    pub step: String,
    /// The metadata after the step.
    pub metadata: BuildMetadata,
    /// The snapshot after the step.
    pub snapshot: SnapshotName,
}

/// The snapshot that a step record names.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SnapshotName {
    /// The rootfs of an image in the store, by image key.
    Image(String),
    /// The snapshot of a step, by step key.
    Step(String),
}

/// The step cache over one cache directory.
#[derive(Clone)]
pub struct StepCache {
    ctx: Ctx,
    fs: Arc<NativeFs>,
    steps_dir: PathBuf,
    fetch_dir: PathBuf,
    limits: BuildLimits,
}

impl std::fmt::Debug for StepCache {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("StepCache")
            .field("steps_dir", &self.steps_dir)
            .field("fetch_dir", &self.fetch_dir)
            .field("limits", &self.limits)
            .finish_non_exhaustive()
    }
}

impl StepCache {
    /// The cache below `cache_dir`.
    /// # Errors
    /// Returns an error if a cache directory cannot be created.
    pub async fn new(
        ctx: Ctx,
        fs: Arc<NativeFs>,
        cache_dir: &Path,
        limits: BuildLimits,
    ) -> SandboxResult<Self> {
        let steps_dir = cache_dir.join("images").join("steps");
        let fetch_dir = cache_dir.join("fetch");
        for path in [&steps_dir, &fetch_dir] {
            fs.create_directory_tree_async(path.clone(), 0o755)
                .await
                .map_err(|error| file_error("create the build cache", path, error))?;
        }
        Ok(Self {
            ctx,
            fs,
            steps_dir,
            fetch_dir,
            limits,
        })
    }

    /// The limits of this cache.
    #[must_use]
    pub fn limits(&self) -> &BuildLimits {
        &self.limits
    }

    /// The directory of the step snapshots.
    #[must_use]
    pub fn steps_dir(&self) -> &Path {
        &self.steps_dir
    }

    /// The directory of the verified downloads.
    #[must_use]
    pub fn fetch_dir(&self) -> &Path {
        &self.fetch_dir
    }

    /// The snapshot file of one step key.
    #[must_use]
    pub fn snapshot_path(&self, key: &str) -> PathBuf {
        self.steps_dir.join(format!("{key}.ext4"))
    }

    /// The record file of one step key.
    #[must_use]
    pub fn record_path(&self, key: &str) -> PathBuf {
        self.steps_dir.join(format!("{key}.json"))
    }

    /// The access-time file of one step key.
    fn used_path(&self, key: &str) -> PathBuf {
        self.steps_dir.join(format!("{key}.used"))
    }

    /// Reads the record of `key`, when it is there and readable.
    pub async fn load(&self, key: &str) -> Option<StepRecord> {
        let body = self
            .fs
            .read_file_prefix_async(self.record_path(key), 1024 * 1024)
            .await
            .ok()?;
        serde_json::from_slice(&body).ok()
    }

    /// The record of a cache hit: its `.json` and its snapshot exist.
    ///
    /// `image_exists` says whether the store holds the image of a
    /// [`SnapshotName::Image`].
    pub async fn hit<F>(
        &self,
        key: &str,
        image_exists: impl FnOnce(String) -> F,
    ) -> Option<StepRecord>
    where
        F: Future<Output = bool>,
    {
        let record = self.load(key).await?;
        let exists = match &record.snapshot {
            SnapshotName::Image(image) => image_exists(image.clone()).await,
            SnapshotName::Step(step) => path_exists(&self.fs, &self.snapshot_path(step)).await,
        };
        exists.then_some(record)
    }

    /// Writes the record of one step.
    ///
    /// # Errors
    /// [`SandboxError::Io`] when the record cannot be written.
    pub async fn save_record(&self, key: &str, record: &StepRecord) -> SandboxResult<()> {
        let json = serde_json::to_vec_pretty(record).map_err(|error| SandboxError::Io {
            op: "encode a step record".to_string(),
            message: error.to_string(),
        })?;
        let temporary = self
            .steps_dir
            .join(format!("{key}.json.tmp-{}", self.random_name()?));
        let stage = self
            .fs
            .create_staging_directory_async(temporary.clone(), 0o700)
            .await
            .map_err(|error| file_error("stage the step record", &temporary, error))?;
        let files = self.fs.with_staging_lifetime(&stage);
        let source = temporary.join("record");
        write_output(&files, &source, json).await?;
        let target = self.record_path(key);
        files
            .rename_entry_async(source, target.clone())
            .await
            .map_err(|error| file_error("publish the step record", &target, error).into())
    }

    /// Publishes one complete work image at `<key>.ext4`.
    ///
    /// A snapshot that already exists keeps the first file (invariant I11).
    ///
    /// # Errors
    /// [`SandboxError::Io`] when the file cannot be renamed.
    pub async fn store_snapshot(&self, key: &str, work: &Path) -> SandboxResult<()> {
        let target = self.snapshot_path(key);
        if !path_exists(&self.fs, &target).await {
            if let Err(error) = self
                .fs
                .link_path_async(work.to_owned(), target.clone())
                .await
            {
                if !path_exists(&self.fs, &target).await {
                    return Err(file_error("publish the step snapshot", &target, error).into());
                }
            }
        }
        self.fs
            .remove_file_entry_async(work.to_owned())
            .await
            .map_err(|error| file_error("remove the work snapshot", work, error).into())
    }

    /// Records that the running build used one step key.
    ///
    /// The content is the wall-clock time as Unix milliseconds, so a later
    /// eviction orders the keys by use without a second metadata call.
    pub async fn touch(&self, key: &str) {
        let millis = self
            .ctx
            .clock()
            .wall_now()
            .duration_since(foundation_compact::SystemTime::UNIX_EPOCH)
            .map_or(0, |duration| {
                u64::try_from(duration.as_millis()).unwrap_or(u64::MAX)
            });
        let path = self.used_path(key);
        if let Err(error) = write_output(&self.fs, &path, millis.to_string().into_bytes()).await {
            tracing::debug!(%error, path = %path.display(), "cannot record step use");
        }
    }

    /// Removes the oldest snapshots until the cache fits `cache_max_bytes`.
    /// Snapshots with the same access time are removed in key order.
    ///
    /// A key in `protected` is never removed: the running build named it.
    pub async fn evict(&self, protected: &HashSet<String>) {
        let mut entries: Vec<(String, u64, u64)> = Vec::new();
        let mut total = 0_u64;
        let paths = match self.fs.list_paths_async(self.steps_dir.clone()).await {
            Ok(paths) => paths,
            Err(error) => {
                tracing::warn!(%error, "cannot list cached build steps");
                return;
            }
        };
        for path in paths {
            let Some(name) = path.file_name().and_then(std::ffi::OsStr::to_str) else {
                continue;
            };
            let Some(key) = name.strip_suffix(".ext4") else {
                continue;
            };
            let Ok(metadata) = self.fs.inspect_path_async(path.clone()).await else {
                continue;
            };
            if !metadata.is_file() {
                continue;
            }
            let size = metadata.len();
            total = total.saturating_add(size);
            entries.push((key.to_string(), size, self.used_millis(key).await));
        }
        if total <= self.limits.cache_max_bytes {
            return;
        }
        entries.sort_unstable_by(|left, right| {
            left.2.cmp(&right.2).then_with(|| left.0.cmp(&right.0))
        });
        for (key, size, _) in entries {
            if total <= self.limits.cache_max_bytes {
                break;
            }
            if protected.contains(&key) {
                continue;
            }
            if self
                .fs
                .remove_file_entry_async(self.snapshot_path(&key))
                .await
                .is_ok()
            {
                total = total.saturating_sub(size);
                for path in [self.record_path(&key), self.used_path(&key)] {
                    if let Err(error) = self.fs.remove_file_entry_async(path.clone()).await {
                        tracing::debug!(%error, path = %path.display(), "cannot remove the cached step record");
                    }
                }
            }
        }
    }

    /// The access time of one key, in Unix milliseconds.
    async fn used_millis(&self, key: &str) -> u64 {
        self.fs
            .read_file_prefix_async(self.used_path(key), 64)
            .await
            .ok()
            .and_then(|body| String::from_utf8_lossy(&body).trim().parse().ok())
            .unwrap_or(0)
    }

    /// A fresh random name for one cache file.
    fn random_name(&self) -> SandboxResult<String> {
        let rng = self.ctx.rng();
        let mut rng = rng.lock().map_err(|_| SandboxError::Io {
            op: "name a cache file".to_string(),
            message: "the random number generator lock is poisoned".to_string(),
        })?;
        Ok(format!("{:016x}", rng.next_u64()))
    }
}
