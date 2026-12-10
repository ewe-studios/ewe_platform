//! Native path operations for synchronous startup and worker boundaries.
use std::path::{Path, PathBuf};
use std::sync::Arc;

#[cfg(unix)]
use std::os::unix::fs::PermissionsExt as _;

#[cfg(unix)]
use super::NativeFs;
use super::{
    fs_metadata_to_vfs, io_err, shared_normalize, write_at_host, NativeFile, NativePathEntries,
    NativePathIterator, NativeRoot, NativeStagingDirectory, OffloadPool, OpenMode, VfsError,
    VfsMetadata, VfsResult,
};

impl NativeRoot {
    pub(super) fn remove_file_entry(&self, path: &Path) -> VfsResult<()> {
        let entry = self.resolve_native(path, false)?;
        match std::fs::remove_file(entry) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(io_err(error)),
        }
    }

    pub(super) fn remove_directory_tree(&self, path: &Path) -> VfsResult<()> {
        let entry = match self.resolve_native(path, false) {
            Ok(entry) => entry,
            Err(error) if matches!(error.current_context(), VfsError::Io { source } if source.kind() == std::io::ErrorKind::NotFound) => {
                return Ok(())
            }
            Err(error) => return Err(error),
        };
        if entry == self.directory || entry.parent().is_none() {
            return Err(VfsError::PermissionDenied {
                path: path.display().to_string(),
            }
            .into());
        }
        match std::fs::remove_dir_all(entry) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(io_err(error)),
        }
    }

    pub(super) fn read_link_path(&self, path: &Path) -> VfsResult<PathBuf> {
        let path = self.resolve_native(path, false)?;
        std::fs::read_link(path).map_err(io_err)
    }

    pub(super) fn inspect_path(&self, path: &Path) -> VfsResult<std::fs::Metadata> {
        let path = self.resolve_native(path, false)?;
        std::fs::symlink_metadata(path).map_err(io_err)
    }

    pub(super) fn stat_path(&self, path: &Path) -> VfsResult<VfsMetadata> {
        let path = self.resolve_native(path, true)?;
        let metadata = std::fs::metadata(path).map_err(io_err)?;
        Ok(fs_metadata_to_vfs(&metadata))
    }

    pub(super) fn create_directory_tree(&self, path: &Path, mode: u32) -> VfsResult<()> {
        let mut builder = std::fs::DirBuilder::new();
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt as _;
            builder.mode(mode);
        }
        #[cfg(not(unix))]
        let _ = mode;
        if self.host_paths {
            return builder
                .recursive(true)
                .create(self.directory.join(path))
                .map_err(io_err);
        }
        let invalid = || VfsError::InvalidPath {
            path: path.display().to_string(),
        };
        let normalized = shared_normalize(path.to_str().ok_or_else(invalid)?)?;
        let mut directory = self.directory.clone();
        for part in Path::new(normalized.trim_start_matches('/')).components() {
            let std::path::Component::Normal(name) = part else {
                return Err(invalid().into());
            };
            directory.push(name);
            match builder.create(&directory) {
                Ok(()) => {}
                Err(error)
                    if error.kind() == std::io::ErrorKind::AlreadyExists
                        && std::fs::symlink_metadata(&directory)
                            .map_err(io_err)?
                            .is_dir() => {}
                Err(error) => return Err(io_err(error)),
            }
        }
        Ok(())
    }

    #[cfg(unix)]
    pub(super) fn ensure_directory_entry(&self, path: &Path, mode: u32) -> VfsResult<()> {
        let entry = self.resolve_native(path, false)?;
        match std::fs::create_dir(&entry) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                return if self.resolve_native(path, true)?.is_dir() {
                    Ok(())
                } else {
                    Err(io_err(error))
                };
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                std::fs::create_dir_all(&entry).map_err(io_err)?;
            }
            Err(error) => return Err(io_err(error)),
        }
        std::fs::set_permissions(entry, std::fs::Permissions::from_mode(mode)).map_err(io_err)
    }

    pub(super) fn ensure_file_entry(&self, path: &Path) -> VfsResult<()> {
        let entry = self.resolve_native(path, false)?;
        match std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(entry)
        {
            Ok(_) => Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => Ok(()),
            Err(error) => Err(io_err(error)),
        }
    }

    #[cfg(unix)]
    pub(super) fn set_path_mode(&self, path: &Path, mode: u32) -> VfsResult<()> {
        let path = self.resolve_native(path, true)?;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).map_err(io_err)
    }

    #[cfg(unix)]
    pub(super) fn symlink_path(&self, target: &Path, link: &Path) -> VfsResult<()> {
        let link = self.resolve_native(link, false)?;
        std::os::unix::fs::symlink(target, link).map_err(io_err)
    }

    pub(super) fn link_path(&self, source: &Path, link: &Path) -> VfsResult<()> {
        let source = self.resolve_native(source, false)?;
        let link = self.resolve_native(link, false)?;
        std::fs::hard_link(source, link).map_err(io_err)
    }
}

#[cfg(unix)]
impl crate::shared::vfs::SyncFs<NativeFs> {
    /// Remove a file entry. An absent entry needs no action.
    /// # Errors
    /// Returns an error for an invalid path or a system failure.
    pub fn remove_file_entry(&self, path: &Path) -> VfsResult<()> {
        self.inner().root.remove_file_entry(path)
    }

    /// Remove a directory tree without following links.
    /// # Errors
    /// Returns an error for an invalid path or a system failure.
    pub fn remove_directory_tree(&self, path: &Path) -> VfsResult<()> {
        self.inner().root.remove_directory_tree(path)
    }

    /// Read the native text of a symbolic link.
    /// # Errors
    /// Returns an error for an invalid path or a system failure.
    pub fn read_link_path(&self, path: &Path) -> VfsResult<PathBuf> {
        self.inner().root.read_link_path(path)
    }

    /// Inspect a native path without following its final link.
    /// # Errors
    /// Returns an error for an invalid path or a system failure.
    pub fn inspect_path(&self, path: &Path) -> VfsResult<std::fs::Metadata> {
        self.inner().root.inspect_path(path)
    }

    /// Inspect a native path and follow links within the scope.
    /// # Errors
    /// Returns an error for an invalid path or a system failure.
    pub fn stat_path(&self, path: &Path) -> VfsResult<VfsMetadata> {
        self.inner().root.stat_path(path)
    }

    /// Create directories and keep the modes of existing directories.
    /// # Errors
    /// Returns an error for an invalid path or a system failure.
    pub fn create_directory_tree(&self, path: &Path, mode: u32) -> VfsResult<()> {
        self.inner().root.create_directory_tree(path, mode)
    }

    /// Ensure the directory exists and set the mode when it is new.
    /// # Errors
    /// Returns an error for an invalid path or a system failure.
    pub fn ensure_directory_entry(&self, path: &Path, mode: u32) -> VfsResult<()> {
        self.inner().root.ensure_directory_entry(path, mode)
    }

    /// Create an empty file when no entry already exists.
    /// # Errors
    /// Returns an error for an invalid path or a system failure.
    pub fn ensure_file_entry(&self, path: &Path) -> VfsResult<()> {
        self.inner().root.ensure_file_entry(path)
    }

    /// Change the mode of a native file.
    /// # Errors
    /// Returns an error for an invalid path or a system failure.
    pub fn set_path_mode(&self, path: &Path, mode: u32) -> VfsResult<()> {
        self.inner().root.set_path_mode(path, mode)
    }

    /// Create a symbolic link with the given native target.
    /// # Errors
    /// Returns an error for an invalid path or a system failure.
    pub fn symlink_path(&self, target: &Path, link: &Path) -> VfsResult<()> {
        self.inner().root.symlink_path(target, link)
    }

    /// Create a hard link without following the final link.
    /// # Errors
    /// Returns an error for an invalid path or a system failure.
    pub fn link_path(&self, source: &Path, link: &Path) -> VfsResult<()> {
        self.inner().root.link_path(source, link)
    }

    /// Write the supplied bytes to a regular host path in the scope.
    /// # Errors
    /// Returns an error if the path cannot be resolved or written.
    pub fn write_path(&self, path: &Path, data: &[u8]) -> VfsResult<()> {
        write_host_bytes(self.inner().root.resolve_native(path, true)?, data)
    }

    /// Open a native path walker that preserves entry name bytes.
    /// # Errors
    /// Returns an error if the directory cannot be opened.
    pub fn stream_paths(&self, path: PathBuf) -> VfsResult<NativePathEntries> {
        open_path_entries(self.inner().root.clone(), self.inner().pool.clone(), path)
    }

    /// Create or truncate a regular file without following its final link.
    /// # Errors
    /// Returns an error for a link, special file, invalid path, or system failure.
    pub fn replace_path(&self, path: PathBuf, mode: u32) -> VfsResult<NativeFile> {
        replace_native_file(
            &self.inner().root,
            self.inner().pool.clone(),
            path,
            mode,
            None,
        )
    }
}

#[cfg(unix)]
impl NativePathEntries {
    /// Read one child path, or return none at the end of the directory.
    /// # Errors
    /// Returns an error if the directory entry cannot be read.
    pub fn next_path(&mut self) -> VfsResult<Option<PathBuf>> {
        read_path_entry(&self.entries, &self.base)
    }
}

#[cfg(unix)]
impl NativeFile {
    /// Write a complete buffer at a byte offset on a synchronous native worker.
    /// # Errors
    /// Returns an error for a read-only handle, invalid offset, or incomplete write.
    pub fn write_all_at(&self, data: &[u8], offset: u64) -> VfsResult<()> {
        if self.mode == OpenMode::Read {
            return Err(VfsError::ReadOnly.into());
        }
        write_all_native_at(&self.file, data, offset)
    }
}

pub(super) fn write_host_bytes(path: PathBuf, data: &[u8]) -> VfsResult<()> {
    std::fs::write(path, data).map_err(io_err)
}

pub(super) fn open_path_entries(
    root: Arc<NativeRoot>,
    pool: OffloadPool,
    path: PathBuf,
) -> VfsResult<NativePathEntries> {
    let directory = root.resolve_native(&path, true)?;
    let entries = std::fs::read_dir(directory).map_err(io_err)?;
    Ok(NativePathEntries {
        entries: Arc::new(std::sync::Mutex::new(NativePathIterator {
            directory: entries,
            _root: root,
        })),
        base: path,
        pool,
    })
}

pub(super) fn read_path_entry(
    entries: &std::sync::Mutex<NativePathIterator>,
    base: &Path,
) -> VfsResult<Option<PathBuf>> {
    let mut entries = entries.lock().map_err(|_| VfsError::Backend {
        message: "native directory walker failed".to_string(),
    })?;
    entries
        .directory
        .next()
        .transpose()
        .map(|entry| entry.map(|entry| base.join(entry.file_name())))
        .map_err(io_err)
}

pub(super) fn replace_native_file(
    root: &NativeRoot,
    pool: OffloadPool,
    path: PathBuf,
    mode: u32,
    stage: Option<NativeStagingDirectory>,
) -> VfsResult<NativeFile> {
    let path = if stage.is_some() {
        path
    } else {
        root.resolve_native(&path, false)?
    };
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create(true).truncate(false);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt as _;
        options
            .mode(mode)
            .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt as _;
        use windows_sys::Win32::Storage::FileSystem::FILE_FLAG_OPEN_REPARSE_POINT;
        options.custom_flags(FILE_FLAG_OPEN_REPARSE_POINT);
    }
    #[cfg(not(unix))]
    let _ = mode;
    let file = options.open(&path).map_err(io_err)?;
    let metadata = file.metadata().map_err(io_err)?;
    if !metadata.is_file() || metadata.file_type().is_symlink() {
        return Err(VfsError::NotAFile {
            path: path.display().to_string(),
        }
        .into());
    }
    file.set_len(0).map_err(io_err)?;
    Ok(NativeFile {
        file,
        path,
        mode: OpenMode::Write,
        pool,
        stage: stage.or_else(|| root.stage.clone()),
    })
}

pub(super) fn write_all_native_at(file: &std::fs::File, data: &[u8], offset: u64) -> VfsResult<()> {
    let mut remaining = data;
    let mut offset = offset;
    while !remaining.is_empty() {
        let count = write_at_host(file, remaining, offset)?;
        if count == 0 {
            return Err(io_err(std::io::ErrorKind::WriteZero.into()));
        }
        remaining = &remaining[count..];
        offset = offset
            .checked_add(count as u64)
            .ok_or_else(|| io_err(std::io::ErrorKind::InvalidInput.into()))?;
    }
    Ok(())
}
