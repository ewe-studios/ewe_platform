//! Stage and publish a set of build output files.

use std::future::Future;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use foundation_core::valtron::{from_future, send};
use foundation_nativeapis::native::vfs::{
    native_fs::{NativeFileLock, NativeStagingDirectory},
    NativeFs,
};
use foundation_nativeapis::shared::vfs::VfsError;

use crate::shared::error::{SandboxError, SandboxResult};

struct Replacement {
    path: PathBuf,
    temporary: PathBuf,
    backup: Option<PathBuf>,
    stage: NativeStagingDirectory,
}

pub(super) struct FilePublication<F> {
    files: Arc<NativeFs>,
    leases: Vec<NativeFileLock>,
    temporary_path: F,
    outputs: Vec<Replacement>,
}

impl<F: Fn(&Path) -> SandboxResult<PathBuf>> FilePublication<F> {
    pub(super) fn new(
        files: Arc<NativeFs>,
        leases: Vec<NativeFileLock>,
        temporary_path: F,
    ) -> Self {
        Self {
            files,
            leases,
            temporary_path,
            outputs: Vec::new(),
        }
    }

    pub(super) async fn prepare<R: Future<Output = SandboxResult<()>>>(
        &mut self,
        path: PathBuf,
        write: impl FnOnce(NativeFs, PathBuf) -> R,
    ) -> SandboxResult<()> {
        let replaced = match self.files.inspect_path_async(path.clone()).await {
            Ok(metadata) if metadata.is_file() => true,
            Ok(_) => {
                return Err(SandboxError::InvalidSpec {
                    field: "build output".into(),
                    reason: format!("{} must be a regular file", path.display()),
                }
                .into());
            }
            Err(error)
                if matches!(error.current_context(),
                VfsError::Io { source } if source.kind() == std::io::ErrorKind::NotFound) =>
            {
                false
            }
            Err(error) => return Err(file_error("inspect build output", &path, error).into()),
        };
        let stage_path = (self.temporary_path)(&path)?;
        let stage = self
            .files
            .create_staging_directory_async(stage_path.clone(), 0o700)
            .await
            .map_err(|error| file_error("stage build output", &stage_path, error))?;
        let files = self.files.with_staging_lifetime(&stage);
        let temporary = stage_path.join("output");
        let backup = if replaced {
            let backup = stage_path.join("backup");
            files
                .clone_path_async(path.clone(), backup.clone())
                .await
                .map_err(|error| file_error("save the previous build output", &path, error))?;
            Some(backup)
        } else {
            None
        };
        write(files, temporary.clone()).await?;
        self.outputs.push(Replacement {
            path,
            temporary,
            backup,
            stage,
        });
        Ok(())
    }

    pub(super) async fn commit(self) -> SandboxResult<()> {
        let (complete, result) = futures::channel::oneshot::channel();
        let Self {
            files,
            leases,
            outputs,
            ..
        } = self;
        send(from_future(async move {
            let result = publish(&files, outputs).await;
            drop(leases);
            let _ = complete.send(result);
        }))
        .map_err(|error| file_error("start publication", Path::new("."), error))?;
        result
            .await
            .map_err(|error| file_error("finish publication", Path::new("."), error))?
    }
}

async fn publish(files: &NativeFs, outputs: Vec<Replacement>) -> SandboxResult<()> {
    for (index, output) in outputs.iter().enumerate() {
        if let Err(error) = files
            .rename_entry_async(output.temporary.clone(), output.path.clone())
            .await
        {
            for previous in outputs[..index].iter().rev() {
                let restored = match &previous.backup {
                    Some(backup) => {
                        files
                            .rename_entry_async(backup.clone(), previous.path.clone())
                            .await
                    }
                    None => files.remove_file_entry_async(previous.path.clone()).await,
                };
                if let Err(restore) = restored {
                    if previous.backup.is_some() {
                        previous.stage.keep_for_recovery();
                    }
                    tracing::error!(%restore, path = %previous.path.display(), backup = ?previous.backup, "cannot restore the previous build output");
                }
            }
            return Err(file_error("publish build output", &output.path, error).into());
        }
    }
    Ok(())
}

pub(super) fn file_error(op: &str, path: &Path, error: impl std::fmt::Display) -> SandboxError {
    SandboxError::Io {
        op: op.to_owned(),
        message: format!("{}: {error}", path.display()),
    }
}

pub(super) async fn write_output(
    files: &NativeFs,
    path: &Path,
    bytes: Vec<u8>,
) -> SandboxResult<()> {
    let file = files
        .replace_path_async(path.to_path_buf(), 0o666)
        .await
        .map_err(|error| file_error("open build output", path, error))?;
    file.write_all_at_async(bytes, 0)
        .await
        .map_err(|error| file_error("write build output", path, error).into())
}

pub(super) async fn publication_lease(
    files: &NativeFs,
    path: &Path,
) -> SandboxResult<NativeFileLock> {
    files
        .try_owned_lock_path_async(path.to_path_buf())
        .await
        .map_err(|error| file_error("lock build output", path, error))?
        .ok_or_else(|| {
            file_error("lock build output", path, "another writer holds the lock").into()
        })
}

pub(super) async fn hash_output(files: &NativeFs, path: &Path) -> SandboxResult<(String, u64)> {
    use foundation_nativeapis::shared::vfs::OpenMode;
    use sha2::{Digest as _, Sha256};

    let file = files
        .open_path_async(path.to_path_buf(), OpenMode::Read)
        .await
        .map_err(|error| file_error("open build output", path, error))?;
    file.read_with_async(|reader| {
        let mut digest = Sha256::new();
        let size = std::io::copy(reader, &mut digest)?;
        Ok((format!("{:x}", digest.finalize()), size))
    })
    .await
    .map_err(|error| file_error("hash build output", path, error).into())
}
