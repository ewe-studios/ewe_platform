//! Portable directory snapshots for Cloudflare sandboxes.

use crate::shared::command::{Command, ExecEvent};
use crate::shared::control::SandboxHandle;
use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::unpack::{UnpackOptions, UnpackReport};
use crate::shared::BoxByteStream;
use futures::StreamExt;

/// The state to save.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SnapshotKind {
    /// Save files, numeric owners and permissions from one directory.
    Filesystem,
    /// Save a running process and its memory.
    Runtime,
}

pub(super) fn directory(path: &str) -> SandboxResult<()> {
    if !path.starts_with('/') || path.contains('\0') || path.split('/').any(|part| part == "..") {
        return Err(SandboxError::InvalidSpec {
            field: "directory".into(),
            reason: "use an absolute guest directory without parent components".into(),
        }
        .into());
    }
    Ok(())
}

/// Stream an uncompressed tape archive (tar) from a guest with the tar utility.
/// The caller must read the stream to completion to verify command success.
///
/// # Errors
/// Reject runtime snapshots and invalid paths before execution.
/// Return a stream error if the archive command fails.
pub async fn export_snapshot(
    source: &SandboxHandle,
    path: &str,
    kind: SnapshotKind,
) -> SandboxResult<BoxByteStream> {
    if kind == SnapshotKind::Runtime {
        return Err(SandboxError::UnsupportedCapability {
            capability: "runtime_snapshot".into(),
        }
        .into());
    }
    directory(path)?;
    let mut process = source
        .exec(Command::new(["tar", "-C", path, "-cf", "-", "."]))
        .await?;
    let events = process.events();
    let stream =
        futures::stream::try_unfold((process, events), |(process, mut events)| async move {
            while let Some(event) = events.next().await {
                match event? {
                    ExecEvent::Stdout(data) => return Ok(Some((data, (process, events)))),
                    ExecEvent::Stderr(_) => continue,
                    ExecEvent::Exit(status) if status.exit_code() == Some(0) => return Ok(None),
                    ExecEvent::Exit(status) => {
                        return Err(SandboxError::Io {
                            op: "export snapshot".into(),
                            message: format!("tar exited with {status:?}"),
                        }
                        .into())
                    }
                }
            }
            Err(SandboxError::StreamLost.into())
        });
    Ok(Box::pin(stream))
}

/// Restore a filesystem archive into an isolated guest directory.
/// The guest unpacker confines entries to the destination and applies the guest limits.
///
/// # Errors
/// Return path, stream or guest unpack errors.
pub async fn restore_snapshot(
    target: &SandboxHandle,
    path: &str,
    data: BoxByteStream,
) -> SandboxResult<UnpackReport> {
    directory(path)?;
    target.unpack(path, data, UnpackOptions::default()).await
}
