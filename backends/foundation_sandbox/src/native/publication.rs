//! Stage and publish a set of build output files.

use std::path::{Path, PathBuf};

use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::host::{EntryKind, HostFs};

struct Replacement {
    path: PathBuf,
    temporary: PathBuf,
    backup: Option<PathBuf>,
}

pub(super) struct FilePublication<'a, F> {
    fs: &'a dyn HostFs,
    temporary_path: F,
    files: Vec<Replacement>,
}

impl<'a, F: Fn(&Path) -> SandboxResult<PathBuf>> FilePublication<'a, F> {
    pub(super) fn new(fs: &'a dyn HostFs, temporary_path: F) -> Self {
        Self {
            fs,
            temporary_path,
            files: Vec::new(),
        }
    }

    pub(super) fn prepare(
        &mut self,
        path: PathBuf,
        stage: impl FnOnce(&Path) -> SandboxResult<()>,
    ) -> SandboxResult<()> {
        let fs = self.fs;
        let temporary = (self.temporary_path)(&path)?;
        let backup = if fs.exists(&path) {
            if fs.entry_meta(&path)?.kind != EntryKind::File {
                return Err(SandboxError::InvalidSpec {
                    field: "build output".into(),
                    reason: format!("{} must be a regular file", path.display()),
                }
                .into());
            }
            Some((self.temporary_path)(&path)?)
        } else {
            None
        };
        let copy = backup
            .as_ref()
            .map(|backup| fs.clone_file(&path, backup))
            .transpose();
        self.files.push(Replacement {
            path,
            temporary: temporary.clone(),
            backup,
        });
        copy?;
        stage(&temporary)
    }

    pub(super) fn commit(mut self) -> SandboxResult<()> {
        let fs = self.fs;
        for index in 0..self.files.len() {
            let file = &self.files[index];
            if let Err(error) = fs.rename(&file.temporary, &file.path) {
                for previous in self.files[..index].iter_mut().rev() {
                    let restore = match &previous.backup {
                        Some(backup) => fs.rename(backup, &previous.path),
                        None => fs.remove_file(&previous.path),
                    };
                    if let Err(restore) = restore {
                        tracing::error!(%restore, path = %previous.path.display(), backup = ?previous.backup, "cannot restore the previous build output");
                        previous.backup = None;
                    }
                }
                return Err(error);
            }
        }
        Ok(())
    }
}

impl<F> Drop for FilePublication<'_, F> {
    fn drop(&mut self) {
        let fs = self.fs;
        for file in &self.files {
            for path in std::iter::once(&file.temporary).chain(file.backup.as_ref()) {
                if let Err(error) = fs.remove_file(path) {
                    tracing::warn!(%error, path = %path.display(), "cannot remove temporary build output");
                }
            }
        }
    }
}
