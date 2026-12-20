//! Store tasks under the verified native host state directory.

use foundation_connectrpc::RpcCtx;
use foundation_errstacks::ErrorTrace;
use foundation_nativeapis::native::vfs::NativeFs;
use foundation_nativeapis::shared::vfs::{AsyncVfsDirectory, AsyncVfsFileSystem, VfsFileType};
use foundation_storage::DeploymentStore;
use sha2::{Digest, Sha256};

use super::history::{HistoryAuthority, HistoryRecord};
use super::{BackgroundExecCaller, ControlService};
use crate::native::storage::NativeDeploymentStore;
use crate::project_deploy::RegistryFiles;
use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::task_history::{
    TaskCaller, TaskHistoryPage, TaskHistoryQuery, TaskHistorySyncRequest, TaskHistorySyncResponse,
    TaskId, TaskScope,
};

#[derive(Clone)]
pub(super) struct NativeHistory {
    files: NativeFs,
    ctx: foundation_context::Ctx,
    authority: HistoryAuthority,
    window: usize,
    record_limit: u64,
}

impl ControlService {
    pub(super) fn native_history(&self, ctx: &RpcCtx) -> SandboxResult<NativeHistory> {
        let store = NativeDeploymentStore::from_ctx(&ctx.ctx)?;
        let plane = self.host_identity.as_ref().unwrap_or_else(|| store.key());
        let (caller, subject) = caller(ctx)?;
        Ok(NativeHistory {
            files: store.state_files().clone(),
            ctx: ctx.ctx.clone(),
            authority: HistoryAuthority {
                scope: TaskScope {
                    plane: plane.clone(),
                    personal: None,
                    caller,
                },
                subject,
            },
            window: self.limits.max_task_history_window,
            record_limit: self.limits.max_message_bytes as u64,
        })
    }
}

impl NativeHistory {
    fn files(&self) -> RegistryFiles<NativeFs> {
        let mut files = RegistryFiles::new(&self.ctx, self.files.clone());
        files.max_record_bytes = self.record_limit;
        files
    }

    fn directory(&self) -> String {
        let scope = format!("{}:{}", self.authority.scope.plane, self.authority.subject);
        format!("/task-history-{:x}", Sha256::digest(scope.as_bytes()))
    }

    pub(super) async fn sync(
        &self,
        input: TaskHistorySyncRequest,
    ) -> SandboxResult<TaskHistorySyncResponse> {
        self.update(&input.id.clone(), input.initial.clone(), |record| {
            record.synchronize(&input, self.window)
        })
        .await
    }

    pub(super) async fn update<T>(
        &self,
        id: &TaskId,
        initial: Option<crate::shared::task_history::TaskDescriptor>,
        update: impl FnOnce(&mut HistoryRecord) -> SandboxResult<T>,
    ) -> SandboxResult<T> {
        let files = self.files();
        let directory = self.directory();
        let name = format!("{id}.toml");
        let _lock = files
            .lock(&directory, ".write.lock")
            .await
            .map_err(|error| io("lock operation history", error))?;
        let saved: Option<HistoryRecord> = files
            .read_private_file(format!("{directory}/{name}"))
            .await
            .map_err(|error| io("read operation history", error))?;
        let created = saved.is_none();
        let mut record = match saved {
            Some(record) => record,
            None => HistoryRecord::new(initial.ok_or_else(missing)?, self.authority.clone())?,
        };
        record.authorize(&self.authority)?;
        let previous = record.snapshot().revision;
        let result = update(&mut record)?;
        if created || previous != record.snapshot().revision {
            files
                .write_private_file(&directory, &name, &record)
                .await
                .map_err(|error| io("save operation history", error))?;
        }
        Ok(result)
    }

    pub(super) async fn list(&self, query: TaskHistoryQuery) -> SandboxResult<TaskHistoryPage> {
        let files = self.files();
        let root = self.directory();
        let _lock = files
            .lock(&root, ".write.lock")
            .await
            .map_err(|error| io("lock operation history", error))?;
        let directory = self
            .files
            .open_directory_async(root.clone())
            .await
            .map_err(|error| io("open operation history", error))?;
        let mut entries = directory
            .list_async()
            .await
            .map_err(|error| io("list operation history", error))?;
        entries.sort_unstable_by(|first, second| first.name.cmp(&second.name));
        let limit = usize::from(query.limit).clamp(1, self.window.max(1));
        let mut tasks = Vec::new();
        let mut next = None;
        for entry in entries {
            let Some(id) = entry
                .name
                .strip_suffix(".toml")
                .and_then(|name| name.parse::<TaskId>().ok())
            else {
                continue;
            };
            if query.after.as_ref().is_some_and(|after| after >= &id) {
                continue;
            }
            if entry.file_type != VfsFileType::Regular {
                return Err(missing());
            }
            let record: HistoryRecord = files
                .read_private_file(format!("{root}/{}", entry.name))
                .await
                .map_err(|error| io("read operation history", error))?
                .ok_or_else(missing)?;
            record.authorize(&self.authority)?;
            let snapshot = record.snapshot();
            if query
                .workload
                .as_ref()
                .is_some_and(|name| snapshot.descriptor.target.workload.as_ref() != Some(name))
            {
                continue;
            }
            if tasks.len() == limit {
                next =
                    tasks
                        .last()
                        .map(|row: &crate::shared::task_history::TaskHistorySnapshot| {
                            row.descriptor.id.clone()
                        });
                break;
            }
            tasks.push(snapshot.clone());
        }
        Ok(TaskHistoryPage { tasks, next })
    }
}

fn caller(ctx: &RpcCtx) -> SandboxResult<(TaskCaller, String)> {
    #[cfg(feature = "native-lan")]
    if let Some(foundation_auth::client_auth::Principal {
        method: foundation_auth::client_auth::AuthMethod::ClientCertificate { fingerprint_sha256 },
        ..
    }) = foundation_connectrpc_auth::get_auth_artifact::<foundation_auth::client_auth::Principal>(
        ctx,
    ) {
        return Ok((TaskCaller::Certificate, fingerprint_sha256.clone()));
    }
    let subject = BackgroundExecCaller::from_rpc(ctx).ok_or(SandboxError::Unauthorized)?;
    let kind = if subject.as_str() == "native-local" {
        TaskCaller::Local
    } else if subject.as_str().starts_with("native-bearer:") {
        TaskCaller::Bearer
    } else {
        return Err(SandboxError::Unauthorized.into());
    };
    Ok((kind, subject.as_str().to_owned()))
}

fn missing() -> ErrorTrace<SandboxError> {
    SandboxError::NotFound {
        what: "task".into(),
    }
    .into()
}

fn io(op: &str, error: impl std::fmt::Display) -> ErrorTrace<SandboxError> {
    SandboxError::Io {
        op: op.into(),
        message: error.to_string(),
    }
    .into()
}
