//! A delta store over any async blob store (Cloudflare D1, R2).
//!
//! WHY: the D1 and R2 deltas used to reach their stores through the sync
//! `Blocking` view and expose async VFS traits that blocked inside async code.
//! The stores are async-only, so the delta is too: [`BlobDelta`] implements
//! [`AsyncVfsFileSystem`] and [`AsyncDeltaStore`] by awaiting
//! [`BlobStore`]. Sync callers wrap it in
//! [`SyncFs`](crate::shared::vfs::sync_bridge::SyncFs), the VFS's sync
//! boundary.
//!
//! Data blocks for new files use stable keys under `vfs/data-id`.
//! Older files use their original blocks under `vfs/data/{path}`.
//! Name records under `vfs/meta/{path}` identify the file's data and metadata.
//! Whiteouts under `vfs/whiteout/{path}` retain their little-endian version.
//!
//! Range operations touch the required blocks. Rename changes name records.
//! Directory listings and reset use [`BlobStore::list_blobs_after`].

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::io::SeekFrom;
use std::num::NonZeroU64;
use std::sync::Arc;

use async_trait::async_trait;
use foundation_context::Ctx;
use foundation_db::{BlobStore, StorageError};
use foundation_errstacks::ErrorTrace;
use futures_lite::StreamExt;
use futures_util::lock::Mutex;

use crate::shared::vfs::async_traits::{
    AsyncDeltaStore, AsyncSeekableVfsFile, AsyncVfsDirectory, AsyncVfsFile, AsyncVfsFileSystem,
};
use crate::shared::vfs::error::{VfsError, VfsResult};
use crate::shared::vfs::types::{
    Checksum, OpenMode, VfsCapabilities, VfsDirEntry, VfsEntryState, VfsFileType, VfsMetadata,
};

mod namespace;

use namespace::{DataKey, DataLayout, Entry, Lookup};

/// The boxed directory type the async directory trait hands back.
type BoxedDir<S> = Box<dyn AsyncVfsDirectory<File = BlobFile<S>, SeekableFile = BlobFile<S>>>;

// By value so it can be passed to `map_err` directly.
#[allow(clippy::needless_pass_by_value)]
fn serr(e: StorageError) -> ErrorTrace<VfsError> {
    ErrorTrace::new(VfsError::Backend {
        message: e.to_string(),
    })
}

fn backend_error(error: impl std::fmt::Display) -> ErrorTrace<VfsError> {
    ErrorTrace::new(VfsError::Backend {
        message: error.to_string(),
    })
}

fn not_found(path: &str) -> ErrorTrace<VfsError> {
    ErrorTrace::new(VfsError::NotFound {
        path: path.to_string(),
    })
}

fn unsupported(operation: &str) -> ErrorTrace<VfsError> {
    ErrorTrace::new(VfsError::Unsupported {
        operation: operation.to_string(),
    })
}

fn file_size_overflow(path: &str) -> ErrorTrace<VfsError> {
    ErrorTrace::new(VfsError::Backend {
        message: format!("file size overflow for {path}"),
    })
}

fn to_usize(n: u64) -> VfsResult<usize> {
    usize::try_from(n).map_err(|_| {
        ErrorTrace::new(VfsError::Backend {
            message: format!("offset {n} does not fit in memory"),
        })
    })
}

/// Decode the little-endian `u64` version stored in a whiteout blob.
fn whiteout_version(bytes: &[u8]) -> u64 {
    bytes
        .get(..8)
        .and_then(|b| <[u8; 8]>::try_from(b).ok())
        .map_or(0, u64::from_le_bytes)
}

fn join(dir: &str, name: &str) -> String {
    if name.starts_with('/') {
        name.to_string()
    } else if dir.ends_with('/') {
        format!("{dir}{name}")
    } else {
        format!("{dir}/{name}")
    }
}

fn path_hash(path: &str) -> u64 {
    let mut h = DefaultHasher::new();
    path.hash(&mut h);
    h.finish()
}

fn new_meta(
    path: &str,
    size: u64,
    file_type: VfsFileType,
    permissions: u32,
    ctx: &Ctx,
) -> VfsMetadata {
    let now = ctx.clock().wall_now();
    VfsMetadata {
        inode: path_hash(path),
        size,
        file_type,
        permissions,
        owner: (0, 0),
        created: Some(now),
        modified: Some(now),
        accessed: Some(now),
        checksum: Checksum::None,
        version: 0,
        state: VfsEntryState::Ready,
    }
}

/// Configuration for [`BlobDelta`].
#[derive(Debug, Clone, Copy)]
pub struct BlobDeltaConfig {
    /// Bytes per stored chunk. A write rewrites only the chunks it touches, so
    /// this bounds the amount rewritten for a small write.
    ///
    /// Default: 64 KiB. Go's `net/http` copies buffers in 32 KiB chunks; 64 KiB
    /// is twice that chunk, which keeps a 4 KiB write to at most two chunks
    /// (one round trip) while a 1 MiB file stays at 16 chunks.
    pub chunk_size: usize,
}

impl Default for BlobDeltaConfig {
    fn default() -> Self {
        Self {
            chunk_size: 64 * 1024,
        }
    }
}

impl BlobDeltaConfig {
    /// The default configuration.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Set the chunk size. A value of zero becomes one byte.
    #[must_use]
    pub fn with_chunk_size(mut self, chunk_size: usize) -> Self {
        self.chunk_size = chunk_size.max(1);
        self
    }
}

/// A delta store over an async blob store. See the module docs.
pub struct BlobDelta<S: BlobStore + 'static> {
    store: Arc<S>,
    names: Arc<Mutex<()>>,
    capabilities: VfsCapabilities,
    chunk_size: usize,
    ctx: Ctx,
}

impl<S: BlobStore + 'static> Clone for BlobDelta<S> {
    fn clone(&self) -> Self {
        Self {
            store: Arc::clone(&self.store),
            names: Arc::clone(&self.names),
            capabilities: self.capabilities,
            chunk_size: self.chunk_size,
            ctx: self.ctx.clone(),
        }
    }
}

impl<S: BlobStore + 'static> BlobDelta<S> {
    /// A delta over `store` with the default configuration.
    #[must_use]
    pub fn from_store(store: S, ctx: Ctx) -> Self {
        Self::from_store_with_config(store, BlobDeltaConfig::default(), ctx)
    }

    /// A delta over `store` with `config`.
    #[must_use]
    pub fn from_store_with_config(store: S, config: BlobDeltaConfig, ctx: Ctx) -> Self {
        Self {
            store: Arc::new(store),
            names: Arc::new(Mutex::new(())),
            capabilities: VfsCapabilities {
                seekable: true,
                symlinks: false,
                permissions_enforced: false,
                event_emission: false,
                persistent: true,
            },
            chunk_size: config.chunk_size.max(1),
            ctx,
        }
    }

    /// The underlying store.
    #[must_use]
    pub fn store(&self) -> &S {
        &self.store
    }

    fn data_prefix(path: &str) -> String {
        format!("vfs/data/{}/", path.trim_start_matches('/'))
    }

    fn chunk_key(prefix: &str, index: u64) -> String {
        format!("{prefix}{index:016x}")
    }

    fn meta_key(path: &str) -> String {
        format!("vfs/meta/{}", path.trim_start_matches('/'))
    }

    fn whiteout_key(path: &str) -> String {
        format!("vfs/whiteout/{}", path.trim_start_matches('/'))
    }

    /// The meta-key prefix for every direct child of `path`.
    fn meta_dir_prefix(path: &str) -> String {
        let trimmed = path.trim_start_matches('/');
        if trimmed.is_empty() {
            "vfs/meta/".to_string()
        } else if trimmed.ends_with('/') {
            format!("vfs/meta/{trimmed}")
        } else {
            format!("vfs/meta/{trimmed}/")
        }
    }

    /// The whiteout-key prefix for every path under `dir`.
    fn whiteout_dir_prefix(dir: &str) -> String {
        let trimmed = dir.trim_start_matches('/');
        if trimmed.is_empty() {
            "vfs/whiteout/".to_string()
        } else if trimmed.ends_with('/') {
            format!("vfs/whiteout/{trimmed}")
        } else {
            format!("vfs/whiteout/{trimmed}/")
        }
    }

    /// All blob keys that start with `prefix`, in sorted order.
    async fn list_keys_after(&self, prefix: &str) -> VfsResult<Vec<String>> {
        let stream = self
            .store
            .list_blobs_after(prefix, None, None)
            .await
            .map_err(serr)?;
        stream
            .collect::<Vec<_>>()
            .await
            .into_iter()
            .collect::<Result<Vec<_>, _>>()
            .map_err(serr)
    }

    async fn read_chunk(&self, prefix: &str, index: u64) -> VfsResult<Option<Vec<u8>>> {
        self.store
            .get_blob(&Self::chunk_key(prefix, index))
            .await
            .map_err(serr)
    }

    async fn read_range(&self, path: &str, offset: u64, len: usize) -> VfsResult<Vec<u8>> {
        if len == 0 {
            return Ok(Vec::new());
        }
        let _guard = self.names.lock().await;
        let Some((entry, mut first)) = self.entry_with_layout(path, true).await? else {
            return Ok(Vec::new());
        };
        let len = to_usize((len as u64).min(entry.metadata.size.saturating_sub(offset)))?;
        if len == 0 {
            return Ok(Vec::new());
        }

        let (prefix, chunk_size) = Self::data_access(&entry)?;
        let mut index = offset / chunk_size;
        let mut start = to_usize(offset % chunk_size)?;
        let mut output = Vec::with_capacity(len);
        while output.len() < len {
            let block = if index == 0 && first.is_some() {
                first.take()
            } else {
                self.read_chunk(&prefix, index).await?
            };
            let count = (to_usize(chunk_size)? - start).min(len - output.len());
            let bytes = block
                .as_deref()
                .and_then(|block| block.get(start..start + count))
                .ok_or_else(|| {
                    backend_error(format!("missing bytes in block {index} for {path}"))
                })?;
            output.extend_from_slice(bytes);
            index += 1;
            start = 0;
        }
        Ok(output)
    }

    async fn chunk_exists(&self, prefix: &str, index: u64) -> VfsResult<bool> {
        self.store
            .blob_exists(&Self::chunk_key(prefix, index))
            .await
            .map_err(serr)
    }

    /// Find the end of a contiguous block range without collecting its keys.
    async fn chunk_end(&self, prefix: &str, first: u64) -> VfsResult<u64> {
        if !self.chunk_exists(prefix, first).await? {
            return Ok(first);
        }
        let mut present = first;
        let mut step = 1u64;
        let mut absent = first.saturating_add(step);
        while self.chunk_exists(prefix, absent).await? {
            if absent == u64::MAX {
                return Err(file_size_overflow(prefix));
            }
            present = absent;
            step = step.saturating_mul(2);
            absent = first.saturating_add(step);
        }
        while absent - present > 1 {
            let middle = present + (absent - present) / 2;
            if self.chunk_exists(prefix, middle).await? {
                present = middle;
            } else {
                absent = middle;
            }
        }
        Ok(absent)
    }

    async fn legacy_size(&self, path: &str, first: &[u8]) -> VfsResult<u64> {
        let prefix = Self::data_prefix(path);
        let last = self.chunk_end(&prefix, 0).await?.saturating_sub(1);
        if last == 0 {
            return Ok(first.len() as u64);
        }
        let tail = self
            .read_chunk(&prefix, last)
            .await?
            .ok_or_else(|| not_found(path))?;
        last.checked_mul(first.len() as u64)
            .and_then(|start| start.checked_add(tail.len() as u64))
            .ok_or_else(|| file_size_overflow(path))
    }

    async fn entry_with_layout(
        &self,
        path: &str,
        hidden: bool,
    ) -> VfsResult<Option<(Entry, Option<Vec<u8>>)>> {
        let lookup = self.lookup_name(path, hidden).await?;
        let legacy = match lookup {
            Lookup::Absent => return Ok(None),
            Lookup::Current(entry)
                if entry.data.is_some() || entry.metadata.file_type != VfsFileType::Regular =>
            {
                return Ok(Some((entry, None)));
            }
            Lookup::Current(entry) => Some(entry.metadata),
            Lookup::Legacy => None,
        };
        let first = self.read_chunk(&Self::data_prefix(path), 0).await?;
        let metadata = match (legacy, first.as_deref()) {
            (Some(meta), _) => meta,
            (None, Some(block)) => new_meta(
                path,
                self.legacy_size(path, block).await?,
                VfsFileType::Regular,
                0o644,
                &self.ctx,
            ),
            (None, None) => return Ok(None),
        };

        // Older entries omit their data reference and block size.
        let first_len = first.as_ref().map_or(0, Vec::len) as u64;
        let width = if first_len > 0 && metadata.size > first_len {
            first_len
        } else {
            (self.chunk_size as u64).max(first_len)
        };
        let data = Some(DataLayout {
            key: DataKey::Legacy(path.trim_start_matches('/').to_owned()),
            width: NonZeroU64::new(width).unwrap_or(NonZeroU64::MIN),
        });
        Ok(Some((Entry { metadata, data }, first)))
    }

    fn data_access(entry: &Entry) -> VfsResult<(String, u64)> {
        let data = entry
            .data
            .as_ref()
            .ok_or_else(|| unsupported("regular file data"))?;
        Ok((data.key.prefix()?, data.width.get()))
    }

    async fn write_range(&self, path: &str, data: &[u8], offset: u64) -> VfsResult<usize> {
        let _guard = self.names.lock().await;
        self.settle_name(path).await?;
        let (entry, first) = self
            .entry_with_layout(path, true)
            .await?
            .ok_or_else(|| not_found(path))?;
        self.write_blocks(path, entry, first, data, offset).await
    }

    async fn write_blocks(
        &self,
        path: &str,
        mut entry: Entry,
        mut first: Option<Vec<u8>>,
        data: &[u8],
        offset: u64,
    ) -> VfsResult<usize> {
        let end = offset
            .checked_add(data.len() as u64)
            .ok_or_else(|| file_size_overflow(path))?;
        let (prefix, chunk_size) = Self::data_access(&entry)?;
        let size = entry.metadata.size;
        let new_size = size.max(end);
        let start = offset.min(size);
        let mut written = 0u64;
        for index in start / chunk_size..end.div_ceil(chunk_size) {
            let block_start = index * chunk_size;
            let block_len = (new_size - block_start).min(chunk_size);
            let copy_start = block_start.max(offset);
            let copy_end = (block_start + block_len).min(end);
            let key = Self::chunk_key(&prefix, index);
            let update = async {
                let mut block;
                let bytes = if copy_start == block_start && copy_end == block_start + block_len {
                    let from = to_usize(copy_start - offset)?;
                    let to = to_usize(copy_end - offset)?;
                    &data[from..to]
                } else {
                    block = if block_start >= size {
                        Vec::new()
                    } else if index == 0 && first.is_some() {
                        first.take().unwrap_or_default()
                    } else {
                        self.read_chunk(&prefix, index).await?.ok_or_else(|| {
                            backend_error(format!("missing block {index} for {path}"))
                        })?
                    };
                    block.truncate(to_usize(size.saturating_sub(block_start).min(block_len))?);
                    block.resize(to_usize(block_len)?, 0);
                    if copy_start < copy_end {
                        let dest =
                            to_usize(copy_start - block_start)?..to_usize(copy_end - block_start)?;
                        let source = to_usize(copy_start - offset)?..to_usize(copy_end - offset)?;
                        block[dest].copy_from_slice(&data[source]);
                    }
                    &block
                };
                self.store.put_blob(&key, bytes).await.map_err(serr)
            }
            .await;
            if let Err(error) = update {
                if written == 0 {
                    return Err(error);
                }
                break;
            }
            written += copy_end.saturating_sub(copy_start);
        }

        entry.metadata.size = if written == data.len() as u64 {
            new_size
        } else {
            size.max(offset + written)
        };
        entry.metadata.modified = Some(self.ctx.clock().wall_now());
        self.store_entry(path, entry).await?;
        to_usize(written)
    }

    async fn truncate_file(&self, path: &str, size: u64) -> VfsResult<()> {
        let _guard = self.names.lock().await;
        self.settle_name(path).await?;
        let (mut entry, first) = self
            .entry_with_layout(path, true)
            .await?
            .ok_or_else(|| not_found(path))?;
        if size > entry.metadata.size {
            self.write_blocks(path, entry, first, &[], size).await?;
            return Ok(());
        }

        let (prefix, chunk_size) = Self::data_access(&entry)?;
        // Publish the new end before removing unreachable blocks.
        entry.metadata.size = size;
        entry.metadata.modified = Some(self.ctx.clock().wall_now());
        self.store_entry(path, entry).await?;
        self.delete_chunks_from(&prefix, size.div_ceil(chunk_size))
            .await
    }

    async fn delete_chunks_from(&self, prefix: &str, first: u64) -> VfsResult<()> {
        let end = self.chunk_end(prefix, first).await?;
        // The remaining range stays contiguous after an interrupted deletion.
        for index in (first..end).rev() {
            self.store
                .delete_blob(&Self::chunk_key(prefix, index))
                .await
                .map_err(serr)?;
        }
        Ok(())
    }

    async fn whiteout(&self, path: &str) -> VfsResult<Option<u64>> {
        match self
            .store
            .get_blob(&Self::whiteout_key(path))
            .await
            .map_err(serr)?
        {
            Some(bytes) => Ok(Some(whiteout_version(&bytes))),
            None => Ok(None),
        }
    }

    async fn stat(&self, path: &str) -> VfsResult<VfsMetadata> {
        let _guard = self.names.lock().await;
        match self.lookup_name(path, false).await? {
            Lookup::Current(entry) => Ok(entry.metadata),
            Lookup::Legacy => {
                let Some(first) = self.read_chunk(&Self::data_prefix(path), 0).await? else {
                    return Err(not_found(path));
                };
                Ok(new_meta(
                    path,
                    self.legacy_size(path, &first).await?,
                    VfsFileType::Regular,
                    0o644,
                    &self.ctx,
                ))
            }
            Lookup::Absent => Err(not_found(path)),
        }
    }

    async fn exists(&self, path: &str) -> VfsResult<bool> {
        let _guard = self.names.lock().await;
        match self.lookup_name(path, false).await? {
            Lookup::Current(_) => Ok(true),
            Lookup::Legacy => self.storage_has_legacy_data(path).await,
            Lookup::Absent => Ok(false),
        }
    }

    async fn storage_has_legacy_data(&self, path: &str) -> VfsResult<bool> {
        self.chunk_exists(&Self::data_prefix(path), 0).await
    }

    async fn create_entry(&self, path: &str, mode: u32, kind: VfsFileType) -> VfsResult<()> {
        let _guard = self.names.lock().await;
        self.settle_name(path).await?;
        if let Some((entry, _)) = self.entry_with_layout(path, true).await? {
            if let Some(data) = entry.data {
                self.delete_chunks_from(&data.key.prefix()?, 0).await?;
            }
        }
        let data = if kind == VfsFileType::Regular {
            Some(DataLayout {
                key: DataKey::Stable(self.next_id()?),
                width: NonZeroU64::new(self.chunk_size as u64).unwrap_or(NonZeroU64::MIN),
            })
        } else {
            None
        };
        let entry = Entry {
            metadata: new_meta(path, 0, kind, mode, &self.ctx),
            data,
        };
        self.store_entry(path, entry).await?;
        self.clear_whiteout(path).await
    }

    async fn create(&self, path: &str, mode: u32) -> VfsResult<BlobFile<S>> {
        self.create_entry(path, mode, VfsFileType::Regular).await?;
        Ok(self.file(path, OpenMode::ReadWrite))
    }

    async fn mkdir(&self, path: &str) -> VfsResult<()> {
        self.create_entry(path, 0o755, VfsFileType::Directory).await
    }

    async fn open(&self, path: &str, mode: OpenMode) -> VfsResult<BlobFile<S>> {
        if !self.exists(path).await? {
            return Err(not_found(path));
        }
        Ok(self.file(path, mode))
    }

    async fn open_directory(&self, path: &str) -> VfsResult<BlobDirectory<S>> {
        let meta = self.stat(path).await?;
        if meta.file_type != VfsFileType::Directory {
            return Err(ErrorTrace::new(VfsError::NotADirectory {
                path: path.to_string(),
            }));
        }
        Ok(BlobDirectory {
            path: path.to_string(),
            delta: self.clone(),
        })
    }

    async fn rename(&self, from: &str, to: &str) -> VfsResult<()> {
        let from = from.trim_start_matches('/');
        let to = to.trim_start_matches('/');
        let _guard = self.names.lock().await;
        if self.retry_rename(from, to).await? {
            return Ok(());
        }
        self.settle_name(from).await?;
        let (source, _) = self
            .entry_with_layout(from, false)
            .await?
            .ok_or_else(|| not_found(from))?;
        if from == to {
            return Ok(());
        }
        self.settle_name(to).await?;
        let before = self
            .entry_with_layout(to, true)
            .await?
            .map(|(entry, _)| entry);
        self.publish_rename(from, to, source, before).await
    }

    async fn add_whiteout(&self, path: &str, version: u64) -> VfsResult<()> {
        let _guard = self.names.lock().await;
        self.settle_name(path).await?;
        self.store
            .put_blob(&Self::whiteout_key(path), &version.to_le_bytes())
            .await
            .map_err(serr)
    }

    fn file(&self, path: &str, mode: OpenMode) -> BlobFile<S> {
        BlobFile {
            path: path.to_string(),
            mode,
            pos: 0,
            delta: self.clone(),
        }
    }
}

/// A file in a [`BlobDelta`]. Reads and writes go to the store; the seekable
/// methods keep a cursor.
pub struct BlobFile<S: BlobStore + 'static> {
    path: String,
    mode: OpenMode,
    pos: u64,
    delta: BlobDelta<S>,
}

impl<S: BlobStore + 'static> BlobFile<S> {
    fn check_writable(&self) -> VfsResult<()> {
        if self.mode == OpenMode::Read {
            return Err(ErrorTrace::new(VfsError::ReadOnly));
        }
        Ok(())
    }
}

#[async_trait]
impl<S: BlobStore + 'static> AsyncVfsFile for BlobFile<S> {
    async fn read_at_async(&self, len: usize, offset: u64) -> VfsResult<Vec<u8>> {
        self.delta.read_range(&self.path, offset, len).await
    }

    async fn write_at_async(&self, data: Vec<u8>, offset: u64) -> VfsResult<usize> {
        self.check_writable()?;
        self.delta.write_range(&self.path, &data, offset).await
    }

    async fn sync_data_async(&self) -> VfsResult<()> {
        // Every write already reached the store.
        Ok(())
    }

    async fn size_async(&self) -> VfsResult<u64> {
        Ok(self.delta.stat(&self.path).await?.size)
    }

    async fn truncate_async(&self, size: u64) -> VfsResult<()> {
        self.check_writable()?;
        self.delta.truncate_file(&self.path, size).await
    }

    async fn metadata_async(&self) -> VfsResult<VfsMetadata> {
        self.delta.stat(&self.path).await
    }
}

#[async_trait]
impl<S: BlobStore + 'static> AsyncSeekableVfsFile for BlobFile<S> {
    async fn read_async(&mut self, len: usize) -> VfsResult<Vec<u8>> {
        let data = self.read_at_async(len, self.pos).await?;
        self.pos += data.len() as u64;
        Ok(data)
    }

    async fn write_async(&mut self, data: Vec<u8>) -> VfsResult<usize> {
        let n = self.write_at_async(data, self.pos).await?;
        self.pos += n as u64;
        Ok(n)
    }

    async fn seek_async(&mut self, pos: SeekFrom) -> VfsResult<u64> {
        let (base, delta) = match pos {
            SeekFrom::Start(p) => {
                self.pos = p;
                return Ok(p);
            }
            SeekFrom::End(d) => (self.size_async().await?, d),
            SeekFrom::Current(d) => (self.pos, d),
        };
        let new_pos = base.checked_add_signed(delta).ok_or_else(|| {
            ErrorTrace::new(VfsError::InvalidPath {
                path: format!("{}: seek before the start", self.path),
            })
        })?;
        self.pos = new_pos;
        Ok(new_pos)
    }

    fn position_async(&self) -> u64 {
        self.pos
    }
}

/// A directory in a [`BlobDelta`].
pub struct BlobDirectory<S: BlobStore + 'static> {
    path: String,
    delta: BlobDelta<S>,
}

#[async_trait]
impl<S: BlobStore + 'static> AsyncVfsDirectory for BlobDirectory<S> {
    type File = BlobFile<S>;
    type SeekableFile = BlobFile<S>;

    fn path(&self) -> String {
        self.path.clone()
    }

    async fn metadata_async(&self) -> VfsResult<VfsMetadata> {
        self.delta.stat(&self.path).await
    }

    async fn list_async(&self) -> VfsResult<Vec<VfsDirEntry>> {
        let prefix = BlobDelta::<S>::meta_dir_prefix(&self.path);
        let mut entries = Vec::new();
        for key in self.delta.list_keys_after(&prefix).await? {
            let Some(name) = key.strip_prefix(&prefix) else {
                continue;
            };
            // Only direct children; nested names carry a `/`.
            if name.is_empty() || name.contains('/') {
                continue;
            }
            let child = join(&self.path, name);
            if let Ok(meta) = self.delta.stat(&child).await {
                entries.push(VfsDirEntry {
                    inode: meta.inode,
                    name: name.to_string(),
                    file_type: meta.file_type,
                });
            }
        }
        Ok(entries)
    }

    async fn get_entry_async(&self, name: String) -> VfsResult<Option<VfsDirEntry>> {
        let path = join(&self.path, &name);
        if !self.delta.exists(&path).await? {
            return Ok(None);
        }
        let meta = self.delta.stat(&path).await?;
        Ok(Some(VfsDirEntry {
            inode: meta.inode,
            name,
            file_type: meta.file_type,
        }))
    }

    async fn create_file_async(&self, name: String, mode: u32) -> VfsResult<Self::File> {
        self.delta.create(&join(&self.path, &name), mode).await
    }

    async fn create_dir_async(&self, name: String) -> VfsResult<BoxedDir<S>> {
        let path = join(&self.path, &name);
        self.delta.mkdir(&path).await?;
        Ok(Box::new(BlobDirectory {
            path,
            delta: self.delta.clone(),
        }))
    }

    async fn remove_entry_async(&self, name: String) -> VfsResult<()> {
        self.delta.add_whiteout(&join(&self.path, &name), 0).await
    }

    async fn rename_entry_async(&self, old_name: String, new_name: String) -> VfsResult<()> {
        self.delta
            .rename(&join(&self.path, &old_name), &join(&self.path, &new_name))
            .await
    }

    async fn open_async(&self, path: String, mode: OpenMode) -> VfsResult<Self::File> {
        self.delta.open(&join(&self.path, &path), mode).await
    }

    async fn open_seekable_async(
        &self,
        path: String,
        mode: OpenMode,
    ) -> VfsResult<Self::SeekableFile> {
        self.delta.open(&join(&self.path, &path), mode).await
    }

    async fn open_directory_async(&self, path: String) -> VfsResult<BoxedDir<S>> {
        let dir = if path == "." {
            self.path.clone()
        } else {
            join(&self.path, &path)
        };
        Ok(Box::new(self.delta.open_directory(&dir).await?))
    }

    async fn stat_async(&self, path: String) -> VfsResult<VfsMetadata> {
        self.delta.stat(&join(&self.path, &path)).await
    }

    async fn exists_async(&self, path: String) -> VfsResult<bool> {
        self.delta.exists(&join(&self.path, &path)).await
    }
}

#[async_trait]
impl<S: BlobStore + 'static> AsyncVfsFileSystem for BlobDelta<S> {
    type File = BlobFile<S>;
    type SeekableFile = BlobFile<S>;
    type Directory = BlobDirectory<S>;

    fn capabilities(&self) -> VfsCapabilities {
        self.capabilities
    }

    async fn stat_async(&self, path: String) -> VfsResult<VfsMetadata> {
        self.stat(&path).await
    }

    async fn exists_async(&self, path: String) -> VfsResult<bool> {
        self.exists(&path).await
    }

    async fn chmod_async(&self, path: String, mode: u32) -> VfsResult<()> {
        let _guard = self.names.lock().await;
        self.settle_name(&path).await?;
        let (mut entry, _) = self
            .entry_with_layout(&path, false)
            .await?
            .ok_or_else(|| not_found(&path))?;
        entry.metadata.permissions = mode;
        self.store_entry(&path, entry).await
    }

    async fn symlink_async(&self, _target: String, _link: String) -> VfsResult<()> {
        Err(unsupported("symlink"))
    }

    async fn readlink_async(&self, _path: String) -> VfsResult<String> {
        Err(unsupported("readlink"))
    }

    async fn rename_async(&self, from: String, to: String) -> VfsResult<()> {
        self.rename(&from, &to).await
    }

    async fn remove_async(&self, path: String) -> VfsResult<()> {
        self.add_whiteout(&path, 0).await
    }

    async fn open_async(&self, path: String, mode: OpenMode) -> VfsResult<Self::File> {
        self.open(&path, mode).await
    }

    async fn open_seekable_async(
        &self,
        path: String,
        mode: OpenMode,
    ) -> VfsResult<Self::SeekableFile> {
        self.open(&path, mode).await
    }

    async fn open_directory_async(&self, path: String) -> VfsResult<Self::Directory> {
        self.open_directory(&path).await
    }

    async fn create_async(&self, path: String, mode: u32) -> VfsResult<Self::File> {
        self.create(&path, mode).await
    }

    async fn mkdir_async(&self, path: String) -> VfsResult<()> {
        self.mkdir(&path).await
    }
}

#[async_trait]
impl<S: BlobStore + 'static> AsyncDeltaStore for BlobDelta<S> {
    async fn add_whiteout_async(&self, path: String, version: u64) -> VfsResult<()> {
        self.add_whiteout(&path, version).await
    }

    async fn is_whiteout_async(&self, path: String) -> VfsResult<Option<u64>> {
        self.whiteout(&path).await
    }

    async fn remove_whiteout_async(&self, path: String) -> VfsResult<()> {
        let _guard = self.names.lock().await;
        self.settle_name(&path).await?;
        self.clear_whiteout(&path).await
    }

    async fn list_whiteouts_async(&self, dir: String) -> VfsResult<Vec<(String, u64)>> {
        let prefix = Self::whiteout_dir_prefix(&dir);
        let mut out = Vec::new();
        for key in self.list_keys_after(&prefix).await? {
            let Some(rel) = key.strip_prefix("vfs/whiteout/") else {
                continue;
            };
            let path = format!("/{rel}");
            let version = match self.store.get_blob(&key).await.map_err(serr)? {
                Some(bytes) => whiteout_version(&bytes),
                None => 0,
            };
            out.push((path, version));
        }
        Ok(out)
    }

    async fn flush_async(&self) -> VfsResult<()> {
        // Every write already reached the store.
        Ok(())
    }

    async fn reset_async(&self) -> VfsResult<()> {
        let _guard = self.names.lock().await;
        for key in self.list_keys_after("vfs/").await? {
            self.store.delete_blob(&key).await.map_err(serr)?;
        }
        Ok(())
    }
}
