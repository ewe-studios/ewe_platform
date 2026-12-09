//! The streamed unpack of a `.tar.gz` archive.
//!
//! The archive is read through the gzip decoder and the tar reader. Each entry
//! goes to the target directory in a bounded copy, so the unpack never holds a
//! whole member in memory (invariant I3).
//!
//! The unpack rejects a path with a `..` part or an absolute path (invariant
//! I5). It also rejects a write through a symbolic link that an earlier entry
//! made, so no entry can escape the target directory. Device nodes are skipped
//! (the Alpine minirootfs has none).

use std::collections::HashSet;
use std::io::Read;
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;

use flate2::read::GzDecoder;
use foundation_core::valtron::block_on_future_scoped;
use foundation_nativeapis::native::vfs::NativeFs;
use foundation_nativeapis::shared::vfs::{
    dynfs::ErasedSeekableFile, LocalSeekableFile, OpenMode, SyncFile,
};
use tar::EntryType;

use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::limits::ArtifactLimits;

/// An input or output failure with its operation.
fn io_error(op: &str, path: &Path, error: &impl std::fmt::Display) -> SandboxError {
    SandboxError::Io {
        op: format!("unpack {op}"),
        message: format!("{}: {error}", path.display()),
    }
}

/// An unsafe path error.
fn unsafe_path(path: &Path) -> SandboxError {
    SandboxError::ArtifactUnsafePath {
        path: path.display().to_string(),
    }
}

/// A too-large error.
fn too_large(limit: u64, message: String) -> SandboxError {
    SandboxError::ArtifactTooLarge { limit, message }
}

/// The safe form of an archive path: no absolute root, no `..` part.
///
/// A `.` part and a repeated `/` are dropped. `None` means the archive root
/// entry (`./`), which names the target directory itself.
fn checked_relative(path: &Path) -> SandboxResult<Option<PathBuf>> {
    let mut safe = PathBuf::new();
    for component in path.components() {
        match component {
            Component::Normal(part) => safe.push(part),
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err(unsafe_path(path).into());
            }
        }
    }
    if safe.as_os_str().is_empty() {
        return Ok(None);
    }
    Ok(Some(safe))
}

/// Whether any parent part of `path` is a symbolic link that this unpack made.
fn passes_through_symlink(path: &Path, symlinks: &HashSet<PathBuf>) -> bool {
    let mut ancestor = PathBuf::new();
    for component in path.components() {
        ancestor.push(component);
        if symlinks.contains(&ancestor) {
            return true;
        }
    }
    false
}

/// Sets the mode of `path`. A non-Unix host has no mode, so it skips the call.
#[cfg(unix)]
fn set_mode(files: &NativeFs, path: &Path, mode: u32) -> SandboxResult<()> {
    block_on_future_scoped(files.set_path_mode_async(path.to_path_buf(), mode & 0o7777))
        .map_err(|error| io_error("chmod", path, &error).into())
}

#[cfg(not(unix))]
fn set_mode(_files: &NativeFs, _path: &Path, _mode: u32) -> SandboxResult<()> {
    Ok(())
}

/// Copies one regular member to `dest` in bounded chunks.
fn write_member(
    files: &NativeFs,
    member: &mut impl Read,
    dest: &Path,
    mode: u32,
    limits: &ArtifactLimits,
    unpacked: &mut u64,
) -> SandboxResult<()> {
    let writer = block_on_future_scoped(files.replace_path_async(dest.to_path_buf()))
        .map_err(|error| io_error("open member", dest, &error))?;
    let mut buffer = vec![0u8; limits.chunk_bytes];
    let mut offset = 0u64;
    loop {
        let read = member
            .read(&mut buffer)
            .map_err(|error| io_error("read member", dest, &error))?;
        if read == 0 {
            break;
        }
        *unpacked = unpacked.saturating_add(read as u64);
        if *unpacked > limits.max_unpacked_bytes {
            return Err(too_large(
                limits.max_unpacked_bytes,
                format!("the archive passed the limit after {} bytes", *unpacked),
            )
            .into());
        }
        block_on_future_scoped(writer.write_all_at_async(buffer[..read].to_vec(), offset))
            .map_err(|error| io_error("write member", dest, &error))?;
        offset = offset.saturating_add(read as u64);
    }
    drop(writer);
    set_mode(files, dest, mode)
}

fn make_directory(files: &NativeFs, path: &Path, mode: u32) -> SandboxResult<()> {
    block_on_future_scoped(files.create_directory_tree_async(path.to_path_buf(), mode))
        .map_err(|error| io_error("make directory", path, &error).into())
}

fn make_parent(files: &NativeFs, dest: &Path) -> SandboxResult<()> {
    if let Some(parent) = dest.parent() {
        make_directory(files, parent, 0o755)?;
    }
    Ok(())
}

/// Unpacks `archive` into `target`.
///
/// The caller makes `target` first and removes it on failure.
///
/// # Errors
/// [`SandboxError::ArtifactUnsafePath`] for an unsafe path,
/// [`SandboxError::ArtifactTooLarge`] for an archive above a limit, and
/// [`SandboxError::Io`] for a read or write failure.
pub fn unpack(
    files: &NativeFs,
    archive: &Path,
    target: &Path,
    limits: &ArtifactLimits,
) -> SandboxResult<()> {
    make_directory(files, target, 0o755)?;
    let file = block_on_future_scoped(files.open_path_async(archive.to_path_buf(), OpenMode::Read))
        .map_err(|error| io_error("open", archive, &error))?;
    let stream = ErasedSeekableFile::new(LocalSeekableFile::new(SyncFile::new(Arc::new(file))));
    let decoder = GzDecoder::new(std::io::BufReader::new(stream));
    let mut reader = tar::Archive::new(decoder);
    let entries = reader
        .entries()
        .map_err(|error| io_error("read index", archive, &error))?;
    let mut unpacked = 0u64;
    let mut count = 0usize;
    let mut symlinks: HashSet<PathBuf> = HashSet::new();
    for entry in entries {
        let mut entry = entry.map_err(|error| io_error("read entry", archive, &error))?;
        count += 1;
        if count > limits.max_entries {
            return Err(too_large(
                u64::try_from(limits.max_entries).unwrap_or(u64::MAX),
                format!("the archive passed the entry limit after {count} entries"),
            )
            .into());
        }
        let raw = entry
            .path()
            .map_err(|error| io_error("read name", archive, &error))?
            .into_owned();
        let mode = entry.header().mode().unwrap_or(0o644);
        let Some(relative) = checked_relative(&raw)? else {
            // The archive root entry names the target directory itself.
            set_mode(files, target, mode)?;
            continue;
        };
        if passes_through_symlink(&relative, &symlinks) {
            return Err(unsafe_path(&raw).into());
        }
        let dest = target.join(&relative);
        match entry.header().entry_type() {
            EntryType::Directory => {
                make_parent(files, &dest)?;
                make_directory(files, &dest, mode)?;
                set_mode(files, &dest, mode)?;
            }
            EntryType::Regular | EntryType::Continuous | EntryType::GNUSparse => {
                make_parent(files, &dest)?;
                write_member(files, &mut entry, &dest, mode, limits, &mut unpacked)?;
            }
            EntryType::Symlink => {
                make_parent(files, &dest)?;
                let link = entry
                    .link_name()
                    .map_err(|error| io_error("read link", archive, &error))?
                    .ok_or_else(|| unsafe_path(&raw))?;
                make_symlink(files, &link, &dest, &raw)?;
                symlinks.insert(relative);
            }
            EntryType::Link => {
                make_parent(files, &dest)?;
                let link = entry
                    .link_name()
                    .map_err(|error| io_error("read link", archive, &error))?
                    .ok_or_else(|| unsafe_path(&raw))?;
                let link_relative = checked_relative(&link)?.ok_or_else(|| unsafe_path(&raw))?;
                if passes_through_symlink(&link_relative, &symlinks) {
                    return Err(unsafe_path(&raw).into());
                }
                block_on_future_scoped(
                    files.link_path_async(target.join(&link_relative), dest.clone()),
                )
                .map_err(|error| io_error("hard link", &dest, &error))?;
            }
            EntryType::Char | EntryType::Block | EntryType::Fifo => {
                tracing::debug!(
                    path = %raw.display(),
                    "artifact unpack skips a device or fifo entry"
                );
            }
            _ => {
                tracing::debug!(path = %raw.display(), "artifact unpack skips an entry");
            }
        }
    }
    Ok(())
}

/// Makes the symbolic link `dest` with the target `link`.
#[cfg(unix)]
fn make_symlink(files: &NativeFs, link: &Path, dest: &Path, _raw: &Path) -> SandboxResult<()> {
    block_on_future_scoped(files.symlink_path_async(link.to_path_buf(), dest.to_path_buf()))
        .map_err(|error| io_error("symlink", dest, &error).into())
}

/// A non-Unix host cannot make a symbolic link. The skip keeps the tree usable
/// for the tests that run there.
#[cfg(not(unix))]
fn make_symlink(_files: &NativeFs, link: &Path, dest: &Path, raw: &Path) -> SandboxResult<()> {
    tracing::debug!(
        path = %raw.display(),
        target = %link.display(),
        dest = %dest.display(),
        "artifact unpack skips a symbolic link on this host"
    );
    Ok(())
}
