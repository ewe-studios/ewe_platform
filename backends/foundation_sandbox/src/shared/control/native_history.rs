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

pub(super) struct NativeOperation {
    history: NativeHistory,
    call: super::history::HistoryCall,
    target: super::history::RemoteTarget,
}

impl ControlService {
    pub(super) async fn begin_native_operation(
        &self,
        ctx: &RpcCtx,
        target: super::history::RemoteTarget,
    ) -> SandboxResult<Option<NativeOperation>> {
        let Some(call) = super::history::HistoryCall::from_rpc(ctx)? else {
            return Ok(None);
        };
        let operation = NativeOperation {
            history: self.native_history(ctx)?,
            call,
            target,
        };
        operation
            .record(super::history::RemoteOutcome::Begin)
            .await?;
        Ok(Some(operation))
    }
}

impl NativeOperation {
    pub(super) async fn record(&self, outcome: super::history::RemoteOutcome) -> SandboxResult<()> {
        let now = super::history::timestamp_ms(&self.history.ctx);
        self.history
            .update(&self.call.id, None, |record| {
                record.apply_remote_action(&self.call, &self.target, outcome, now)
            })
            .await
    }
}

#[cfg(all(unix, feature = "workload-delivery", feature = "images"))]
pub(super) mod image {
    use foundation_connectrpc::RpcCtx;

    use super::NativeHistory;
    use crate::shared::control::history::{timestamp_ms, HistoryCall, ImageBuildAction};
    use crate::shared::control::ControlService;
    use crate::shared::error::SandboxResult;
    use crate::shared::rpc::image_build::{ImageBuildEvent, ImageBuildOperation};
    use crate::shared::task_history::ImageBuildStatus;

    pub(in crate::shared::control) struct ImageBuildHistory {
        history: NativeHistory,
        call: HistoryCall,
        receipt: String,
        input: Option<String>,
    }

    impl ControlService {
        pub(in crate::shared::control) async fn begin_image_build_history(
            &self,
            ctx: &RpcCtx,
            operation: &ImageBuildOperation,
            action: ImageBuildAction<'_>,
        ) -> SandboxResult<Option<ImageBuildHistory>> {
            let Some(call) = HistoryCall::from_rpc(ctx)? else {
                return Ok(None);
            };
            let history = self.native_history(ctx)?;
            let input = history
                .update(&call.id, None, |record| {
                    record.begin_image_build(&call, &operation.id, action, timestamp_ms(&ctx.ctx))
                })
                .await?;
            Ok(Some(ImageBuildHistory {
                history,
                call,
                receipt: operation.id.clone(),
                input,
            }))
        }
    }

    impl ImageBuildHistory {
        pub(in crate::shared::control) fn input(&self) -> Option<&str> {
            self.input.as_deref()
        }

        pub(in crate::shared::control) async fn observe(
            &self,
            event: Option<&ImageBuildEvent>,
        ) -> SandboxResult<()> {
            let status = event.map(|event| match event {
                ImageBuildEvent::Running => ImageBuildStatus::Running,
                ImageBuildEvent::Ready { .. } => ImageBuildStatus::Ready,
                ImageBuildEvent::Failed { .. } => ImageBuildStatus::Failed,
                ImageBuildEvent::Cancelled => ImageBuildStatus::Canceled,
                ImageBuildEvent::TimedOut => ImageBuildStatus::TimedOut,
                ImageBuildEvent::Expired => ImageBuildStatus::Expired,
            });
            self.history
                .update(&self.call.id, None, |record| {
                    record.observe_image_build(
                        &self.call,
                        &self.receipt,
                        self.input(),
                        status,
                        timestamp_ms(&self.history.ctx),
                    )
                })
                .await
        }
    }
}

#[cfg(feature = "workload-delivery")]
mod activation {
    use foundation_connectrpc::RpcCtx;

    use super::NativeHistory;
    use crate::shared::control::history::{timestamp_ms, HistoryCall};
    use crate::shared::control::ControlService;
    use crate::shared::error::SandboxResult;
    use crate::shared::guest_deploy::{WorkloadReceipt, WorkloadStatus};
    use crate::shared::ids::SlaveName;
    use crate::shared::task_history::{
        TaskEvidence, TaskOperation, TaskReason, TaskState, TaskStep,
    };

    #[derive(Clone)]
    pub(crate) struct ActivationHistory {
        history: NativeHistory,
        call: HistoryCall,
        receipt: String,
    }

    impl ControlService {
        pub(crate) async fn activation_history(
            &self,
            ctx: &RpcCtx,
            receipt: &WorkloadReceipt,
        ) -> SandboxResult<Option<ActivationHistory>> {
            let Some(call) = HistoryCall::from_rpc(ctx)? else {
                return Ok(None);
            };
            let history = self.native_history(ctx)?;
            history
                .update(&call.id, None, |record| {
                    record.authorize_activation(&call, &receipt.id)
                })
                .await?;
            Ok(Some(ActivationHistory {
                history,
                call,
                receipt: receipt.id.clone(),
            }))
        }
    }

    impl ActivationHistory {
        pub(crate) async fn begin(&self, workload: &SlaveName) -> SandboxResult<()> {
            self.history
                .update(&self.call.id, None, |record| {
                    record.confirm_call(
                        &self.call,
                        &[TaskOperation::Deploy, TaskOperation::Replace],
                        workload,
                    )?;
                    record.record_with_metadata(
                        timestamp_ms(&self.history.ctx),
                        TaskStep::Select,
                        TaskState::Running,
                        Some(TaskEvidence::NativeReceipt {
                            receipt: self.receipt.clone(),
                        }),
                        None,
                        self.call.metadata(),
                    )
                })
                .await
        }

        pub(crate) async fn finish(&self, status: &WorkloadStatus) -> SandboxResult<()> {
            self.history
                .update(&self.call.id, None, |record| {
                    let now = timestamp_ms(&self.history.ctx);
                    if let WorkloadStatus::Ready(result) = status {
                        return record.confirm_selection(
                            &self.call,
                            &self.receipt,
                            now,
                            result.id.clone(),
                            None,
                        );
                    }
                    record.authorize_activation(&self.call, &self.receipt)?;
                    record.record(
                        now,
                        TaskStep::Reconcile,
                        TaskState::Blocked,
                        None,
                        Some(TaskReason::ProviderOutcomeUnknown),
                    )
                })
                .await
        }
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
