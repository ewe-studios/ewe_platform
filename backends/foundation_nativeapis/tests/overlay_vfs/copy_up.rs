use std::future::{pending, poll_fn, Future};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::task::Poll;

use async_trait::async_trait;
use foundation_context::Ctx;
use foundation_nativeapis::shared::vfs::{
    AsyncVfsDirectory, AsyncVfsFile, AsyncVfsFileSystem, MemoryDelta, OpenMode, OverlayFileSystem,
    VfsCapabilities, VfsDirEntry, VfsError, VfsFileType, VfsMetadata, VfsResult,
};
use foundation_vfs::EmptySeekableFile;
use tracing_test::traced_test;

const DATA: &[u8] = b"one file with multiple short reads";
const CHUNK_SIZE: usize = 7;
const SOURCE: &str = "/source";
const TARGET: &str = "/target";

fn context() -> Ctx {
    Ctx::fixed(Arc::new(foundation_context::MonotonicClock::new()))
}

#[derive(Clone, Copy)]
enum ReadBehavior {
    Normal,
    Fail,
    Pause,
}

#[derive(Clone)]
struct Source {
    metadata: VfsMetadata,
    behavior: ReadBehavior,
    reached_second_read: Arc<AtomicBool>,
}

impl Source {
    fn new(behavior: ReadBehavior) -> Self {
        Self {
            metadata: VfsMetadata::new_file(2, DATA.len() as u64, 0o751, &context()),
            behavior,
            reached_second_read: Arc::new(AtomicBool::new(false)),
        }
    }
}

#[async_trait]
impl AsyncVfsFile for Source {
    async fn read_at_async(&self, len: usize, offset: u64) -> VfsResult<Vec<u8>> {
        assert!(len <= CHUNK_SIZE, "copy requests {len} bytes per read");
        let start = usize::try_from(offset).unwrap();
        if start != 0 {
            self.reached_second_read.store(true, Ordering::Relaxed);
            match self.behavior {
                ReadBehavior::Normal => {}
                ReadBehavior::Fail => {
                    return Err(VfsError::Backend {
                        message: "read failed after the first chunk".into(),
                    }
                    .into());
                }
                ReadBehavior::Pause => pending().await,
            }
        }
        let end = (start + len.min(3)).min(DATA.len());
        Ok(DATA[start..end].to_vec())
    }

    async fn write_at_async(&self, _data: Vec<u8>, _offset: u64) -> VfsResult<usize> {
        Err(VfsError::ReadOnly.into())
    }

    async fn sync_data_async(&self) -> VfsResult<()> {
        Err(VfsError::ReadOnly.into())
    }

    async fn size_async(&self) -> VfsResult<u64> {
        Ok(self.metadata.size)
    }

    async fn truncate_async(&self, _size: u64) -> VfsResult<()> {
        Err(VfsError::ReadOnly.into())
    }

    async fn metadata_async(&self) -> VfsResult<VfsMetadata> {
        Ok(self.metadata.clone())
    }
}

type SourceDirBox = Box<dyn AsyncVfsDirectory<File = Source, SeekableFile = EmptySeekableFile>>;

#[async_trait]
impl AsyncVfsDirectory for Source {
    type File = Source;
    type SeekableFile = EmptySeekableFile;

    fn path(&self) -> String {
        "/".into()
    }

    async fn metadata_async(&self) -> VfsResult<VfsMetadata> {
        AsyncVfsFileSystem::stat_async(self, "/".into()).await
    }

    async fn list_async(&self) -> VfsResult<Vec<VfsDirEntry>> {
        Ok(vec![VfsDirEntry {
            inode: self.metadata.inode,
            name: SOURCE[1..].into(),
            file_type: VfsFileType::Regular,
        }])
    }

    async fn get_entry_async(&self, name: String) -> VfsResult<Option<VfsDirEntry>> {
        Ok(self
            .list_async()
            .await?
            .into_iter()
            .find(|entry| entry.name == name))
    }

    async fn create_file_async(&self, _name: String, _mode: u32) -> VfsResult<Self::File> {
        Err(VfsError::ReadOnly.into())
    }

    async fn create_dir_async(&self, _name: String) -> VfsResult<SourceDirBox> {
        Err(VfsError::ReadOnly.into())
    }

    async fn remove_entry_async(&self, _name: String) -> VfsResult<()> {
        Err(VfsError::ReadOnly.into())
    }

    async fn rename_entry_async(&self, _old_name: String, _new_name: String) -> VfsResult<()> {
        Err(VfsError::ReadOnly.into())
    }

    async fn open_async(&self, path: String, mode: OpenMode) -> VfsResult<Self::File> {
        AsyncVfsFileSystem::open_async(self, path, mode).await
    }

    async fn open_seekable_async(
        &self,
        path: String,
        mode: OpenMode,
    ) -> VfsResult<Self::SeekableFile> {
        AsyncVfsFileSystem::open_seekable_async(self, path, mode).await
    }

    async fn open_directory_async(&self, path: String) -> VfsResult<SourceDirBox> {
        Ok(Box::new(
            AsyncVfsFileSystem::open_directory_async(self, path).await?,
        ))
    }

    async fn stat_async(&self, path: String) -> VfsResult<VfsMetadata> {
        AsyncVfsFileSystem::stat_async(self, path).await
    }

    async fn exists_async(&self, path: String) -> VfsResult<bool> {
        AsyncVfsFileSystem::exists_async(self, path).await
    }
}

#[async_trait]
impl AsyncVfsFileSystem for Source {
    type File = Source;
    type SeekableFile = EmptySeekableFile;
    type Directory = Source;

    fn capabilities(&self) -> VfsCapabilities {
        VfsCapabilities::default()
    }

    fn copy_chunk_size(&self) -> usize {
        CHUNK_SIZE
    }

    async fn stat_async(&self, path: String) -> VfsResult<VfsMetadata> {
        match path.as_str() {
            SOURCE => Ok(self.metadata.clone()),
            "/" => Ok(VfsMetadata::new_directory(1, 0o755, &context())),
            _ => Err(VfsError::NotFound { path }.into()),
        }
    }

    async fn exists_async(&self, path: String) -> VfsResult<bool> {
        Ok(matches!(path.as_str(), SOURCE | "/"))
    }

    async fn chmod_async(&self, _path: String, _mode: u32) -> VfsResult<()> {
        Err(VfsError::ReadOnly.into())
    }

    async fn symlink_async(&self, _target: String, _link: String) -> VfsResult<()> {
        Err(VfsError::ReadOnly.into())
    }

    async fn readlink_async(&self, path: String) -> VfsResult<String> {
        Err(VfsError::NotASymlink { path }.into())
    }

    async fn rename_async(&self, _from: String, _to: String) -> VfsResult<()> {
        Err(VfsError::ReadOnly.into())
    }

    async fn remove_async(&self, _path: String) -> VfsResult<()> {
        Err(VfsError::ReadOnly.into())
    }

    async fn open_async(&self, path: String, mode: OpenMode) -> VfsResult<Self::File> {
        if path != SOURCE {
            return Err(VfsError::NotFound { path }.into());
        }
        assert_eq!(mode, OpenMode::Read);
        Ok(self.clone())
    }

    async fn open_seekable_async(
        &self,
        _path: String,
        _mode: OpenMode,
    ) -> VfsResult<Self::SeekableFile> {
        Err(VfsError::Unsupported {
            operation: "seek".into(),
        }
        .into())
    }

    async fn open_directory_async(&self, path: String) -> VfsResult<Self::Directory> {
        if path != "/" {
            return Err(VfsError::NotADirectory { path }.into());
        }
        Ok(self.clone())
    }

    async fn create_async(&self, _path: String, _mode: u32) -> VfsResult<Self::File> {
        Err(VfsError::ReadOnly.into())
    }

    async fn mkdir_async(&self, _path: String) -> VfsResult<()> {
        Err(VfsError::ReadOnly.into())
    }
}

fn overlay(behavior: ReadBehavior) -> OverlayFileSystem<Source, MemoryDelta> {
    OverlayFileSystem::new(Source::new(behavior), MemoryDelta::new(context()))
}

#[test]
#[traced_test]
fn copy_up_reads_in_configured_chunks_and_preserves_content() {
    futures_lite::future::block_on(async {
        let files = overlay(ReadBehavior::Normal);
        let file = files
            .open_async(SOURCE.into(), OpenMode::ReadWrite)
            .await
            .unwrap();

        assert_eq!(file.read_at_async(DATA.len(), 0).await.unwrap(), DATA);
        assert_eq!(file.metadata_async().await.unwrap().permissions, 0o751);
    });
}

#[test]
#[traced_test]
fn copy_up_removes_incomplete_data_after_a_read_error() {
    futures_lite::future::block_on(async {
        let files = overlay(ReadBehavior::Fail);
        let error = files
            .rename_async(SOURCE.into(), TARGET.into())
            .await
            .unwrap_err();

        assert!(files.base().reached_second_read.load(Ordering::Relaxed));
        assert_eq!(
            error.current_context().to_string(),
            "backend error: read failed after the first chunk"
        );
        assert!(files.exists_async(SOURCE.into()).await.unwrap());
        assert!(!files.exists_async(TARGET.into()).await.unwrap());
        let delta_root = files
            .delta()
            .open_directory_async("/".into())
            .await
            .unwrap();
        assert!(delta_root.list_async().await.unwrap().is_empty());
    });
}

#[test]
#[traced_test]
fn copy_up_hides_incomplete_data_during_a_read() {
    futures_lite::future::block_on(async {
        let files = overlay(ReadBehavior::Pause);
        let mut copying = Box::pin(files.rename_async(SOURCE.into(), TARGET.into()));
        poll_fn(|context| {
            assert!(copying.as_mut().poll(context).is_pending());
            Poll::Ready(())
        })
        .await;

        assert!(files.base().reached_second_read.load(Ordering::Relaxed));
        assert!(files.exists_async(SOURCE.into()).await.unwrap());
        assert!(!files.exists_async(TARGET.into()).await.unwrap());
        let root = files.open_directory_async("/".into()).await.unwrap();
        let entries = root.list_async().await.unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].name, "source");

        drop(copying);
        files.create_async(TARGET.into(), 0o644).await.unwrap();
        let shadow = files
            .delta()
            .open_directory_async("/".into())
            .await
            .unwrap();
        let entries = shadow.list_async().await.unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].name, "target");
    });
}
