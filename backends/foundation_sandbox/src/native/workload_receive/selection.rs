//! Store the authoritative generation of each named guest.

use foundation_context::Ctx;
use foundation_nativeapis::native::vfs::NativeFs;
use foundation_nativeapis::shared::vfs::{
    AsyncVfsDirectory as _, AsyncVfsFileSystem as _, VfsError, VfsFileType,
};
use serde::{Deserialize, Serialize};

use crate::project_deploy::{RegistryError, RegistryFiles};
use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::guest_deploy::WorkloadBegin;
use crate::shared::ids::{SandboxId, SlaveName};

use super::{invalid, io};

const SELECTIONS: &str = "/guest-deployments";

#[derive(Clone, Deserialize, Serialize)]
pub(super) struct Generation {
    pub(super) id: SandboxId,
    pub(super) upload: String,
    pub(super) begin: WorkloadBegin,
    pub(super) running: bool,
    previous: Vec<SandboxId>,
}

impl Generation {
    pub(super) fn new(id: SandboxId, upload: String, mut begin: WorkloadBegin) -> Self {
        begin.requirements.expected_id = None;
        Self {
            id,
            upload,
            begin,
            running: true,
            previous: Vec::new(),
        }
    }

    pub(super) fn replaces(&self, id: &SandboxId) -> bool {
        self.previous.contains(id)
    }

    fn name(&self) -> &SlaveName {
        &self.begin.requirements.name
    }
}

pub(super) struct Selections {
    files: NativeFs,
    registry: RegistryFiles<NativeFs>,
}

impl Selections {
    pub(super) fn new(ctx: &Ctx, files: NativeFs) -> Self {
        Self {
            registry: RegistryFiles::new(ctx, files.clone()),
            files,
        }
    }

    pub(super) async fn read(&self, name: &SlaveName) -> SandboxResult<Option<Generation>> {
        self.read_key(&selection_key(name)).await
    }

    async fn read_key(&self, key: &str) -> SandboxResult<Option<Generation>> {
        let file = format!("{SELECTIONS}/{key}.toml");
        let found: Option<Generation> = self
            .registry
            .read_private_file(file)
            .await
            .map_err(|error| io("read the selected guest generation", &error))?;
        if found
            .as_ref()
            .is_some_and(|record| selection_key(record.name()) != key)
        {
            return Err(invalid("the stored guest name does not match its key").into());
        }
        Ok(found)
    }

    pub(super) async fn list(&self) -> SandboxResult<Vec<Generation>> {
        let directory = match self
            .files
            .open_directory_async(SELECTIONS.to_string())
            .await
        {
            Ok(directory) => directory,
            Err(error)
                if matches!(error.current_context(), VfsError::NotFound { .. })
                    || matches!(error.current_context(), VfsError::Io { source } if source.kind() == std::io::ErrorKind::NotFound) =>
            {
                return Ok(Vec::new())
            }
            Err(error) => return Err(io("open the guest generation directory", &error)),
        };
        let mut selections = Vec::new();
        let entries = directory
            .list_async()
            .await
            .map_err(|error| io("list selected guest generations", &error))?;
        for entry in entries {
            if entry.file_type != VfsFileType::Regular {
                continue;
            }
            let Some(key) = entry.name.strip_suffix(".toml") else {
                continue;
            };
            if let Some(selection) = self.read_key(key).await? {
                selections.push(selection);
            }
        }
        Ok(selections)
    }

    /// Compare the current selection while the registry owns the write lease.
    pub(super) async fn select(
        &self,
        expected: Option<&SandboxId>,
        previous_guest: Option<&SandboxId>,
        mut next: Generation,
        begin_publication: impl FnOnce() -> SandboxResult<()> + Send,
    ) -> SandboxResult<()> {
        let name = next.name().clone();
        let _lease = self.lock(&name).await?;
        let current = self.read(&name).await?;
        if current.as_ref().map(|selected| &selected.id) != expected {
            return Err(name_conflict(&name).into());
        }
        if let Some(current) = current {
            next.previous = current.previous;
            if next.id != current.id {
                next.previous.push(current.id);
            }
        }
        if let Some(previous) = previous_guest {
            if &next.id != previous && !next.previous.contains(previous) {
                next.previous.push(previous.clone());
            }
        }
        begin_publication()?;
        self.write(&next).await
    }

    pub(super) async fn stop(&self, name: &SlaveName, expected: &SandboxId) -> SandboxResult<()> {
        let _lease = self.lock(name).await?;
        let Some(mut selected) = self.read(name).await? else {
            return Ok(());
        };
        if &selected.id != expected || !selected.running {
            return Ok(());
        }
        selected.running = false;
        self.write(&selected).await
    }

    async fn lock(
        &self,
        name: &SlaveName,
    ) -> SandboxResult<foundation_nativeapis::native::vfs::native_fs::NativeFileLock> {
        self.registry
            .lock(SELECTIONS, &format!("{}.lock", selection_key(name)))
            .await
            .map_err(|error| match error {
                RegistryError::Busy => name_conflict(name).into(),
                error => io("lock the selected guest generation", &error),
            })
    }

    async fn write(&self, selected: &Generation) -> SandboxResult<()> {
        self.registry
            .write_private_file(
                SELECTIONS,
                &format!("{}.toml", selection_key(selected.name())),
                selected,
            )
            .await
            .map_err(|error| io("write the selected guest generation", &error))
    }
}

fn selection_key(name: &SlaveName) -> String {
    crate::native::artifacts::sha256_hex(name.as_str().as_bytes())
}

fn name_conflict(name: &SlaveName) -> SandboxError {
    SandboxError::NameConflict {
        name: name.to_string(),
    }
}
