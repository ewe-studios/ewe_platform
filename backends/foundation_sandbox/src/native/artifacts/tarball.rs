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

use flate2::read::GzDecoder;
use foundation_core::valtron::{run_background_job, Pipe, PipeSender};
use foundation_nativeapis::native::vfs::{native_fs::NativeFile, NativeFs};
use foundation_nativeapis::shared::vfs::OpenMode;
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

enum Extract {
    Directory(PathBuf, u32),
    Open(PathBuf),
    Write(Vec<u8>, u64),
    Mode(PathBuf, u32),
    Symlink(PathBuf, PathBuf),
    HardLink(PathBuf, PathBuf),
}

type Command = (Extract, std::sync::mpsc::SyncSender<()>);

// The decoder emits one operation and waits for its acknowledgement on the
// background pool. The consumer can then open files on the separate VFS pool.
fn send(ops: &PipeSender<Command>, operation: Extract) -> SandboxResult<()> {
    let (done, waiting) = std::sync::mpsc::sync_channel(1);
    let canceled = || SandboxError::Io {
        op: "unpack archive".to_owned(),
        message: "the extraction stopped".to_owned(),
    };
    ops.try_send((operation, done)).map_err(|_| canceled())?;
    waiting.recv().map_err(|_| canceled().into())
}

fn make_parent(ops: &PipeSender<Command>, dest: &Path) -> SandboxResult<()> {
    if let Some(parent) = dest.parent() {
        send(ops, Extract::Directory(parent.to_path_buf(), 0o755))?;
    }
    Ok(())
}

fn decode(
    file: NativeFile,
    archive: &Path,
    target: &Path,
    limits: &ArtifactLimits,
    ops: &PipeSender<Command>,
) -> SandboxResult<()> {
    let decoder = GzDecoder::new(std::io::BufReader::new(file.into_reader()));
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
            send(ops, Extract::Mode(target.to_path_buf(), mode))?;
            continue;
        };
        if passes_through_symlink(&relative, &symlinks) {
            return Err(unsafe_path(&raw).into());
        }
        let dest = target.join(&relative);
        match entry.header().entry_type() {
            EntryType::Directory => {
                make_parent(ops, &dest)?;
                send(ops, Extract::Directory(dest.clone(), mode))?;
                send(ops, Extract::Mode(dest, mode))?;
            }
            EntryType::Regular | EntryType::Continuous | EntryType::GNUSparse => {
                make_parent(ops, &dest)?;
                send(ops, Extract::Open(dest.clone()))?;
                write_member(ops, &mut entry, &dest, limits, &mut unpacked)?;
                send(ops, Extract::Mode(dest, mode))?;
            }
            EntryType::Symlink => {
                make_parent(ops, &dest)?;
                let link = entry
                    .link_name()
                    .map_err(|error| io_error("read link", archive, &error))?
                    .ok_or_else(|| unsafe_path(&raw))?;
                send(ops, Extract::Symlink(link.into_owned(), dest))?;
                symlinks.insert(relative);
            }
            EntryType::Link => {
                make_parent(ops, &dest)?;
                let link = entry
                    .link_name()
                    .map_err(|error| io_error("read link", archive, &error))?
                    .ok_or_else(|| unsafe_path(&raw))?;
                let link_relative = checked_relative(&link)?.ok_or_else(|| unsafe_path(&raw))?;
                if passes_through_symlink(&link_relative, &symlinks) {
                    return Err(unsafe_path(&raw).into());
                }
                send(ops, Extract::HardLink(target.join(link_relative), dest))?;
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

fn write_member(
    ops: &PipeSender<Command>,
    member: &mut impl Read,
    dest: &Path,
    limits: &ArtifactLimits,
    unpacked: &mut u64,
) -> SandboxResult<()> {
    let mut buffer = vec![0; limits.chunk_bytes];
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
        send(ops, Extract::Write(buffer[..read].to_vec(), offset))?;
        offset = offset.saturating_add(read as u64);
    }
    Ok(())
}

/// Unpacks a compressed archive inside the caller's staging directory.
/// # Errors
/// Returns an error for an invalid archive, unsafe member, limit, or file operation.
pub async fn unpack(
    files: &NativeFs,
    archive: &Path,
    target: &Path,
    limits: &ArtifactLimits,
) -> SandboxResult<()> {
    files
        .create_directory_tree_async(target.to_path_buf(), 0o755)
        .await
        .map_err(|error| io_error("make the extraction directory", target, &error))?;
    let file = files
        .open_path_async(archive.to_path_buf(), OpenMode::Read)
        .await
        .map_err(|error| io_error("open archive", archive, &error))?;
    let (ops, commands) = Pipe::with_depth(1);
    let (decoded, result) = futures::channel::oneshot::channel();
    let archive_path = archive.to_path_buf();
    let target = target.to_path_buf();
    let limits = limits.clone();
    run_background_job(move || {
        let result = decode(file, &archive_path, &target, &limits, &ops);
        drop(ops);
        let _ = decoded.send(result);
    })
    .map_err(|error| io_error("start archive decoder", archive, &error))?;

    let mut open = None;
    while let Some((operation, done)) = commands.receive().await {
        apply(files, &mut open, operation).await?;
        done.try_send(())
            .map_err(|error| io_error("acknowledge archive member", archive, &error))?;
    }
    result
        .await
        .map_err(|error| io_error("finish archive decoder", archive, &error))?
}

async fn apply(
    files: &NativeFs,
    open: &mut Option<(NativeFile, PathBuf)>,
    operation: Extract,
) -> SandboxResult<()> {
    match operation {
        Extract::Directory(path, mode) => files
            .create_directory_tree_async(path.clone(), mode)
            .await
            .map_err(|error| io_error("make directory", &path, &error).into()),
        Extract::Open(path) => {
            let file = files
                .replace_path_async(path.clone(), 0o600)
                .await
                .map_err(|error| io_error("open member", &path, &error))?;
            *open = Some((file, path));
            Ok(())
        }
        Extract::Write(bytes, offset) => {
            let (file, path) = open.as_ref().ok_or_else(|| SandboxError::Io {
                op: "write member".to_owned(),
                message: "the archive did not open a member".to_owned(),
            })?;
            file.write_all_at_async(bytes, offset)
                .await
                .map_err(|error| io_error("write member", path, &error).into())
        }
        Extract::Mode(path, mode) => {
            drop(open.take());
            #[cfg(unix)]
            files
                .set_path_mode_async(path.clone(), mode & 0o7777)
                .await
                .map_err(|error| io_error("chmod", &path, &error))?;
            #[cfg(not(unix))]
            let _ = (path, mode);
            Ok(())
        }
        Extract::Symlink(link, path) => {
            #[cfg(unix)]
            files
                .symlink_path_async(link, path.clone())
                .await
                .map_err(|error| io_error("symlink", &path, &error))?;
            #[cfg(not(unix))]
            tracing::debug!(target = %link.display(), dest = %path.display(), "artifact unpack skips a symbolic link on this host");
            Ok(())
        }
        Extract::HardLink(link, path) => files
            .link_path_async(link, path.clone())
            .await
            .map_err(|error| io_error("hard link", &path, &error).into()),
    }
}
