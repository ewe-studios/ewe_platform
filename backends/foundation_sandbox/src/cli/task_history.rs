//! Inspect and recover tasks through the verified operator scope.

use std::sync::Arc;

use clap::{Args, Subcommand};
use foundation_context::Ctx;
use foundation_tasks::TaskError;

use crate::host_client::{FileHostRegistry, HostEndpoint, HostName, NamedHostClient};
use crate::native::task_history::{TaskRecord, TaskRun, TaskStore, TaskStoreError};
#[cfg(all(unix, feature = "images", feature = "workload-delivery"))]
use crate::shared::control::SandboxRpcClient;
use crate::shared::control::{record::created_unix_ms, SandboxProvider};
use crate::shared::ids::SlaveName;
use crate::shared::limits::SandboxLimits;
use crate::shared::task_history::{
    TaskCaller, TaskClaim, TaskDescriptor, TaskEvidence, TaskHistoryQuery,
    TaskHistoryRecoverRequest, TaskHistoryReleaseRequest, TaskHistorySyncRequest, TaskId,
    TaskOperation, TaskReason, TaskRecovery, TaskScope, TaskState, TaskStep, TaskTarget,
    TaskTiming,
};

/// Inspect retained sandbox operations.
#[derive(Debug, Args)]
pub struct TasksArgs {
    #[cfg(all(unix, feature = "images", feature = "workload-delivery"))]
    #[command(flatten)]
    direct: super::sandbox::ConnectArgs,
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// List task records in the selected scope.
    List {
        #[arg(long)]
        host: Option<HostName>,
        #[arg(long)]
        workload: Option<SlaveName>,
        #[arg(long)]
        status: Option<String>,
        #[arg(long = "type")]
        operation: Option<String>,
        #[arg(long)]
        since_ms: Option<u64>,
        #[arg(long)]
        until_ms: Option<u64>,
    },
    /// Show the retained events and verified state of one task.
    Show(Selection),
    /// Continue from the confirmed checkpoint.
    Resume(Selection),
    /// Start a new attempt after reconciling the previous one.
    Retry(Selection),
    /// Request cancellation and remove a confirmed inactive candidate.
    Cancel(Selection),
}

#[derive(Debug, Args)]
struct Selection {
    id: TaskId,
    #[arg(long)]
    host: Option<HostName>,
}

#[derive(serde::Serialize)]
struct TaskDetail<'a> {
    #[serde(flatten)]
    record: &'a TaskRecord,
    client_timing: TaskTiming,
    #[serde(skip_serializing_if = "Option::is_none")]
    control_plane_timing: Option<TaskTiming>,
}

struct History {
    scope: TaskScope,
    host: HostName,
    endpoint: Option<HostEndpoint>,
    store: Arc<TaskStore>,
    remote: Option<Arc<dyn SandboxProvider>>,
    #[cfg(all(unix, feature = "images", feature = "workload-delivery"))]
    direct: Option<Arc<SandboxRpcClient>>,
}

impl History {
    async fn open(
        ctx: &Ctx,
        client: &NamedHostClient,
        host: HostName,
        limits: &SandboxLimits,
    ) -> Result<Self, TaskError> {
        let files = super::hosts::host_files(ctx)
            .await
            .map_err(TaskError::operation)?;
        let (scope, endpoint, remote) = if host.is_local() {
            let registry = FileHostRegistry::new(ctx, files.clone());
            let plane = registry
                .local_identity(ctx)
                .await
                .map_err(TaskError::operation)?;
            (
                TaskScope {
                    plane,
                    personal: None,
                    caller: TaskCaller::Local,
                },
                None,
                None,
            )
        } else {
            let (session, scope, endpoint) = client
                .task_session(&host)
                .await
                .map_err(TaskError::operation)?;
            (scope, endpoint, Some(session.provider))
        };
        Ok(Self {
            scope,
            host,
            endpoint,
            store: Arc::new(TaskStore::new(ctx, files, limits)),
            remote,
            #[cfg(all(unix, feature = "images", feature = "workload-delivery"))]
            direct: None,
        })
    }

    #[cfg(all(unix, feature = "images", feature = "workload-delivery"))]
    async fn open_direct(
        ctx: &Ctx,
        client: Arc<SandboxRpcClient>,
        caller: Option<TaskCaller>,
        probe: &crate::shared::rpc::messages::ProbeResponse,
        limits: &SandboxLimits,
    ) -> Result<Option<Self>, TaskError> {
        let Some((plane, caller)) = probe
            .host_identity
            .clone()
            .zip(caller)
            .filter(|_| probe.personal_host.is_none())
        else {
            return Ok(None);
        };
        let result = client
            .task_history_list(TaskHistoryQuery {
                after: None,
                workload: None,
                limit: 1,
            })
            .await;
        if let Err(error) = result {
            if error.current_context().code() == foundation_connectrpc::Code::Unimplemented
                || matches!(
                    error.current_context(),
                    crate::shared::error::SandboxError::HostNotConfigured
                )
            {
                return Ok(None);
            }
            return Err(TaskError::operation(error));
        }
        let files = super::hosts::host_files(ctx)
            .await
            .map_err(TaskError::operation)?;
        Ok(Some(Self {
            scope: TaskScope {
                plane,
                personal: None,
                caller,
            },
            host: "direct".parse().map_err(TaskError::operation)?,
            endpoint: None,
            store: Arc::new(TaskStore::new(ctx, files, limits)),
            remote: Some(client.clone()),
            direct: Some(client),
        }))
    }

    async fn list(
        &self,
        workload: Option<&SlaveName>,
        limits: &SandboxLimits,
    ) -> Result<Vec<TaskRecord>, TaskError> {
        // The server keeps bearer subjects separate within one public caller kind.
        let mut records = if self.scope.caller == TaskCaller::Bearer {
            Vec::new()
        } else {
            self.store
                .list(&self.scope)
                .await
                .map_err(TaskError::operation)?
        };
        if let Some(remote) = &self.remote {
            let mut after = None;
            loop {
                let page = remote
                    .task_history_list(TaskHistoryQuery {
                        after: after.clone(),
                        workload: workload.cloned(),
                        limit: u16::try_from(limits.max_task_history_window).unwrap_or(u16::MAX),
                    })
                    .await
                    .map_err(TaskError::operation)?;
                for snapshot in page.tasks {
                    if snapshot.descriptor.scope != self.scope {
                        return Err(TaskError::operation(TaskStoreError::Conflict));
                    }
                    if let Some(saved) = records
                        .iter_mut()
                        .find(|record| record.descriptor.id == snapshot.descriptor.id)
                    {
                        if saved.descriptor != snapshot.descriptor
                            || saved
                                .remote
                                .as_ref()
                                .is_some_and(|current| snapshot.revision < current.revision)
                        {
                            return Err(TaskError::operation(TaskStoreError::Conflict));
                        }
                        saved.remote = Some(snapshot);
                    } else {
                        let mut record = self
                            .store
                            .import(snapshot.descriptor.clone())
                            .await
                            .map_err(TaskError::operation)?;
                        record.remote = Some(snapshot);
                        records.push(record);
                    }
                }
                match page.next {
                    None => break,
                    Some(cursor) if after.as_ref().is_none_or(|last| last < &cursor) => {
                        after = Some(cursor);
                    }
                    _ => return Err(TaskError::operation(TaskStoreError::Conflict)),
                }
            }
        }
        Ok(records)
    }

    async fn find(&self, id: &TaskId) -> Result<TaskRecord, TaskError> {
        if self.scope.caller == TaskCaller::Bearer {
            return self.find_remote(id).await;
        }
        if let Some(record) = self
            .store
            .read(&self.scope, id)
            .await
            .map_err(TaskError::operation)?
        {
            if self.remote.is_some() {
                match TaskRun::recover(
                    self.store.clone(),
                    record.descriptor.clone(),
                    self.remote.clone(),
                )
                .await
                {
                    Ok(task) => return task.sync().await.map_err(TaskError::operation),
                    Err(TaskStoreError::Busy) => {}
                    Err(error) => return Err(TaskError::operation(error)),
                }
            }
            return Ok(record);
        }
        self.find_remote(id).await
    }

    async fn find_remote(&self, id: &TaskId) -> Result<TaskRecord, TaskError> {
        let remote = self
            .remote
            .as_ref()
            .ok_or_else(|| TaskError::operation(TaskStoreError::Missing))?;
        let reply = remote
            .task_history_sync(TaskHistorySyncRequest {
                id: id.clone(),
                initial: None,
                events: Vec::new(),
                after_server_sequence: 0,
                after_client_sequence: 0,
            })
            .await
            .map_err(TaskError::operation)?;
        if reply.snapshot.descriptor.scope != self.scope || &reply.snapshot.descriptor.id != id {
            return Err(TaskError::operation(TaskStoreError::Conflict));
        }
        let saved = self
            .store
            .import(reply.snapshot.descriptor.clone())
            .await
            .map_err(TaskError::operation)?;
        match TaskRun::recover(
            self.store.clone(),
            reply.snapshot.descriptor,
            self.remote.clone(),
        )
        .await
        {
            Ok(run) => run.sync().await.map_err(TaskError::operation),
            Err(TaskStoreError::Busy) => Ok(saved),
            Err(error) => Err(TaskError::operation(error)),
        }
    }
}

/// Open a command context with its durable task and verified scope.
pub(super) async fn start(
    ctx: &Ctx,
    limits: &SandboxLimits,
    host: Option<&HostName>,
    workload: Option<&SlaveName>,
    operation: TaskOperation,
) -> Result<Ctx, TaskError> {
    let client = super::hosts::client(ctx, limits)
        .await
        .map_err(TaskError::operation)?;
    let (host, replacing) = client
        .task_host(host, workload)
        .await
        .map_err(TaskError::operation)?;
    let history = History::open(ctx, &client, host, limits).await?;
    let operation = if replacing && operation == TaskOperation::Deploy {
        TaskOperation::Replace
    } else {
        operation
    };
    begin(ctx, &history, workload, operation, None).await
}

async fn begin(
    ctx: &Ctx,
    history: &History,
    workload: Option<&SlaveName>,
    operation: TaskOperation,
    parent: Option<TaskId>,
) -> Result<Ctx, TaskError> {
    let descriptor = TaskDescriptor {
        id: TaskId::generate(ctx),
        parent,
        operation,
        scope: history.scope.clone(),
        target: TaskTarget {
            host: history.host.clone(),
            workload: workload.cloned(),
        },
        created_ms: created_unix_ms(ctx),
    };
    let scope = ctx.fork();
    let synchronized = history.remote.is_some();
    let run = TaskRun::start(
        ctx,
        history.store.clone(),
        descriptor,
        history.remote.clone(),
    )
    .await
    .map_err(TaskError::operation)?;
    if synchronized {
        scope.store(run.id().clone());
        scope.store(history.scope.clone());
    }
    scope.store(run);
    Ok(scope)
}

#[cfg(all(unix, feature = "images", feature = "workload-delivery"))]
pub(super) async fn start_image_operation(
    ctx: &Ctx,
    limits: &SandboxLimits,
    client: Arc<SandboxRpcClient>,
    caller: Option<TaskCaller>,
    probe: &crate::shared::rpc::messages::ProbeResponse,
    operation: TaskOperation,
) -> Result<Ctx, TaskError> {
    if let Some(history) = History::open_direct(ctx, client, caller, probe, limits).await? {
        return begin(ctx, &history, None, operation, None).await;
    }
    start_local(ctx, limits, None, operation).await
}

/// Record an operation that runs directly on this operator.
pub(super) async fn start_local(
    ctx: &Ctx,
    limits: &SandboxLimits,
    workload: Option<&SlaveName>,
    operation: TaskOperation,
) -> Result<Ctx, TaskError> {
    start(ctx, limits, Some(&HostName::local()), workload, operation).await
}

pub(super) async fn complete_result(
    ctx: &Ctx,
    result: foundation_tasks::TaskResult,
) -> foundation_tasks::TaskResult {
    let saved = finish(ctx, result.is_ok()).await;
    result.and(saved)
}

fn requires_remote_outcome(operation: TaskOperation) -> bool {
    matches!(
        operation,
        TaskOperation::Deploy
            | TaskOperation::Replace
            | TaskOperation::List
            | TaskOperation::Fetch
            | TaskOperation::Create
            | TaskOperation::Stop
            | TaskOperation::Kill
            | TaskOperation::Run
            | TaskOperation::Exec
            | TaskOperation::Cleanup
            | TaskOperation::Build
    )
}

/// Save the terminal status or leave an unresolved write visible.
pub(super) async fn finish(ctx: &Ctx, success: bool) -> Result<(), TaskError> {
    let run = ctx
        .get::<TaskRun>()
        .ok_or_else(|| TaskError::operation(TaskStoreError::Missing))?;
    let current = run.current().await.map_err(TaskError::operation)?;
    if matches!(
        current.state,
        TaskState::Blocked | TaskState::Canceled | TaskState::Completed
    ) {
        run.sync().await.map_err(TaskError::operation)?;
        return Ok(());
    }
    if current.cancellation_requested
        || current
            .client_events
            .last()
            .is_some_and(|event| event.reason == Some(TaskReason::CleanupPending))
    {
        run.sync().await.map_err(TaskError::operation)?;
        return Ok(());
    }
    let (state, reason) = if success {
        let synchronized = run.sync().await.map_err(TaskError::operation)?;
        if requires_remote_outcome(current.descriptor.operation)
            && synchronized
                .remote
                .as_ref()
                .is_some_and(|remote| remote.state != TaskState::Completed)
        {
            (TaskState::Waiting, Some(TaskReason::RemoteUnavailable))
        } else {
            (TaskState::Completed, None)
        }
    } else {
        (TaskState::Failed, Some(TaskReason::RequestFailed))
    };
    run.event(ctx, TaskStep::Complete, state, None, reason)
        .await
        .map_err(TaskError::operation)?;
    run.sync().await.map_err(TaskError::operation)?;
    Ok(())
}

pub(super) async fn dispatch(ctx: &Ctx, args: TasksArgs, limits: &SandboxLimits) -> i32 {
    match run(ctx, args, limits).await {
        Ok(()) => 0,
        Err(error) => {
            eprintln!("ewe_sandbox tasks: {error}");
            i32::from(error.exit_code())
        }
    }
}

async fn run(ctx: &Ctx, args: TasksArgs, limits: &SandboxLimits) -> Result<(), TaskError> {
    let host = match &args.command {
        Command::List { host, .. } => host.as_ref(),
        Command::Show(selection)
        | Command::Resume(selection)
        | Command::Retry(selection)
        | Command::Cancel(selection) => selection.host.as_ref(),
    };
    let history = task_command_history(ctx, &args, host, limits).await?;
    let command = args.command;
    match command {
        Command::List {
            workload,
            status,
            operation,
            since_ms,
            until_ms,
            ..
        } => {
            let status = status.map(parse_enum::<TaskState>).transpose()?;
            let operation = operation.map(parse_enum::<TaskOperation>).transpose()?;
            let records = history.list(workload.as_ref(), limits).await?;
            for record in records {
                let created = record.descriptor.created_ms;
                let state = if requires_remote_outcome(record.descriptor.operation)
                    && !matches!(record.state, TaskState::Blocked | TaskState::Waiting)
                {
                    record
                        .remote
                        .as_ref()
                        .map_or(record.state, |remote| remote.state)
                } else {
                    record.state
                };
                if workload
                    .as_ref()
                    .is_some_and(|name| Some(name) != record.descriptor.target.workload.as_ref())
                    || status.is_some_and(|expected| expected != state)
                    || operation.is_some_and(|expected| expected != record.descriptor.operation)
                    || since_ms.is_some_and(|minimum| created < minimum)
                    || until_ms.is_some_and(|maximum| created > maximum)
                {
                    continue;
                }
                println!(
                    "{} {:?} {:?} {}",
                    record.descriptor.id,
                    record.descriptor.operation,
                    state,
                    record.descriptor.target.host
                );
            }
        }
        Command::Show(selection) => {
            let record = history.find(&selection.id).await?;
            let detail = TaskDetail {
                client_timing: record.client_timing(),
                control_plane_timing: record
                    .remote
                    .as_ref()
                    .map(|_| TaskTiming::from_events(None, &record.server_events)),
                record: &record,
            };
            println!(
                "{}",
                serde_json::to_string_pretty(&detail).map_err(TaskError::operation)?
            );
        }
        Command::Resume(selection) => {
            recover(ctx, &history, &selection.id, TaskRecovery::Resume, limits).await?;
        }
        Command::Retry(selection) => {
            recover(ctx, &history, &selection.id, TaskRecovery::Retry, limits).await?;
        }
        Command::Cancel(selection) => {
            recover(ctx, &history, &selection.id, TaskRecovery::Cancel, limits).await?;
        }
    }
    Ok(())
}

async fn task_command_history(
    ctx: &Ctx,
    args: &TasksArgs,
    host: Option<&HostName>,
    limits: &SandboxLimits,
) -> Result<History, TaskError> {
    #[cfg(all(unix, feature = "images", feature = "workload-delivery"))]
    {
        if args.direct.connect.is_some() || args.direct.token_file.is_some() {
            if host.is_some() {
                return Err(TaskError::operation("choose --host or --connect"));
            }
            let (client, caller) = super::sandbox::open_direct_client(ctx, &args.direct, limits)
                .await
                .map_err(|_| TaskError::operation("open the explicit image build host"))?;
            let probe = client.probe_info().await.map_err(TaskError::operation)?;
            return History::open_direct(ctx, Arc::new(client), caller, &probe, limits)
                .await?
                .ok_or_else(|| {
                    TaskError::operation(
                        "the explicit connection has no verified task history scope",
                    )
                });
        }
    }
    #[cfg(not(all(unix, feature = "images", feature = "workload-delivery")))]
    let _ = args;
    let client = super::hosts::client(ctx, limits)
        .await
        .map_err(TaskError::operation)?;
    History::open(
        ctx,
        &client,
        host.cloned().unwrap_or_else(HostName::local),
        limits,
    )
    .await
}

async fn recover(
    ctx: &Ctx,
    history: &History,
    id: &TaskId,
    action: TaskRecovery,
    limits: &SandboxLimits,
) -> Result<(), TaskError> {
    let current = history.find(id).await?;
    let action = if current.cancellation_requested {
        TaskRecovery::Cancel
    } else {
        action
    };
    if matches!(current.state, TaskState::Completed | TaskState::Canceled)
        && current.recovery.is_none()
    {
        return Err(TaskError::operation(TaskStoreError::Complete));
    }
    #[cfg(all(unix, feature = "images", feature = "workload-delivery"))]
    if history.direct.is_some()
        && current.descriptor.operation == TaskOperation::Fetch
        && action == TaskRecovery::Cancel
    {
        return Err(TaskError::operation("cancel the original image build task"));
    }
    if action == TaskRecovery::Cancel && current.recovery.is_none() {
        history
            .store
            .request_cancel(ctx, &history.scope, id)
            .await
            .map_err(TaskError::operation)?;
    }
    let task = match TaskRun::recover(
        history.store.clone(),
        current.descriptor,
        history.remote.clone(),
    )
    .await
    {
        Ok(task) => task,
        Err(TaskStoreError::Busy) if action == TaskRecovery::Cancel => return Ok(()),
        Err(error) => return Err(TaskError::operation(error)),
    };
    let current = task.sync().await.map_err(TaskError::operation)?;
    if let Some(intent) = current
        .recovery
        .as_ref()
        .filter(|intent| intent.release_ready)
    {
        return release_claim(history, task, &current, &intent.id).await;
    }
    let scoped = ctx.fork();
    if history.remote.is_some() {
        scoped.store(id.clone());
        scoped.store(history.scope.clone());
    }
    #[cfg(all(unix, feature = "images", feature = "workload-delivery"))]
    if let Some(client) = &history.direct {
        return recover_image(&scoped, task, history, &current, client, action).await;
    }
    super::deploy::install_worker_deployer(&scoped, limits);
    let client = super::hosts::client(&scoped, limits)
        .await
        .map_err(TaskError::operation)?;
    if current.recovery.is_none()
        && current
            .remote
            .as_ref()
            .is_some_and(|remote| remote.state == TaskState::Completed)
    {
        return reconcile_closed_task(&scoped, &task, &client, history, current, action, limits)
            .await;
    }
    let claim = task
        .recovery_intent(ctx, action)
        .await
        .map_err(TaskError::operation)?;
    if let (Some(provider), Some(snapshot)) = (&history.remote, &current.remote) {
        provider
            .task_history_recover(TaskHistoryRecoverRequest {
                id: id.clone(),
                expected_revision: snapshot.revision,
                action,
                claim: claim.clone(),
            })
            .await
            .map_err(TaskError::operation)?;
        task.sync().await.map_err(TaskError::operation)?;
        scoped.store(TaskClaim(claim.clone()));
    }
    let result = recover_operation(&scoped, &task, &client, history, action, limits).await;
    task.mark_release_ready(&claim)
        .await
        .map_err(TaskError::operation)?;
    let current = task.sync().await.map_err(TaskError::operation)?;
    let released = release_claim(history, task, &current, &claim).await;
    result.and(released)
}

#[cfg(all(unix, feature = "images", feature = "workload-delivery"))]
async fn recover_image(
    ctx: &Ctx,
    task: TaskRun,
    history: &History,
    current: &TaskRecord,
    client: &SandboxRpcClient,
    action: TaskRecovery,
) -> Result<(), TaskError> {
    let receipt = current
        .server_events
        .iter()
        .chain(&current.client_events)
        .find_map(|event| match event.evidence.as_ref() {
            Some(TaskEvidence::ImageBuild { receipt, .. }) => Some(receipt.clone()),
            _ => None,
        })
        .ok_or_else(|| TaskError::operation("the task has no image build receipt"))?;
    let snapshot = current
        .remote
        .as_ref()
        .ok_or_else(|| TaskError::operation(TaskStoreError::Remote))?;
    let terminal = matches!(snapshot.state, TaskState::Completed | TaskState::Canceled);
    if terminal && current.recovery.is_none() {
        return confirm_image_terminal(ctx, &task, current, &receipt, snapshot.state, action).await;
    }
    let claim = task
        .recovery_intent(ctx, action)
        .await
        .map_err(TaskError::operation)?;
    client
        .task_history_recover(TaskHistoryRecoverRequest {
            id: task.id().clone(),
            expected_revision: snapshot.revision,
            action,
            claim: claim.clone(),
        })
        .await
        .map_err(TaskError::operation)?;
    task.sync().await.map_err(TaskError::operation)?;
    let result = if terminal {
        confirm_image_terminal(ctx, &task, current, &receipt, snapshot.state, action).await
    } else {
        ctx.store(TaskClaim(claim.clone()));
        let client = client.with_task_context(ctx.clone());
        let operation = crate::shared::rpc::image_build::ImageBuildOperation { id: receipt };
        super::image_build_service::recover_receipt(ctx, &task, &client, operation, action).await
    };
    task.mark_release_ready(&claim)
        .await
        .map_err(TaskError::operation)?;
    let current = task.sync().await.map_err(TaskError::operation)?;
    let released = release_claim(history, task, &current, &claim).await;
    result.and(released)
}

#[cfg(all(unix, feature = "images", feature = "workload-delivery"))]
async fn confirm_image_terminal(
    ctx: &Ctx,
    task: &TaskRun,
    current: &TaskRecord,
    receipt: &str,
    state: TaskState,
    action: TaskRecovery,
) -> Result<(), TaskError> {
    use crate::shared::task_history::ImageBuildStatus;

    let status = if state == TaskState::Completed {
        ImageBuildStatus::Ready
    } else {
        ImageBuildStatus::Canceled
    };
    let evidence = current
        .server_events
        .iter()
        .rev()
        .find_map(|event| {
            if let Some(
                evidence @ TaskEvidence::ImageBuild {
                    receipt: saved,
                    status: Some(observed),
                    ..
                },
            ) = event.evidence.as_ref()
            {
                if saved == receipt && *observed == status && event.state == state {
                    return Some(evidence.clone());
                }
            }
            None
        })
        .ok_or_else(|| TaskError::operation(TaskStoreError::Conflict))?;
    if current.state != state {
        task.event(ctx, TaskStep::Build, state, Some(evidence), None)
            .await
            .map_err(TaskError::operation)?;
        task.sync().await.map_err(TaskError::operation)?;
    }
    if state == TaskState::Completed && action == TaskRecovery::Cancel {
        return Err(TaskError::operation(TaskStoreError::Complete));
    }
    println!("{receipt} {status:?}");
    Ok(())
}

async fn reconcile_closed_task(
    ctx: &Ctx,
    task: &TaskRun,
    client: &NamedHostClient,
    history: &History,
    current: TaskRecord,
    action: TaskRecovery,
    limits: &SandboxLimits,
) -> Result<(), TaskError> {
    match current.descriptor.operation {
        TaskOperation::Deploy | TaskOperation::Replace => {
            restore_confirmed_selection(ctx, task, client, history, &current, action, limits).await
        }
        TaskOperation::List | TaskOperation::Fetch => {
            recover_completed_read(ctx, task, history, current, action, limits).await
        }
        TaskOperation::Create
        | TaskOperation::Stop
        | TaskOperation::Kill
        | TaskOperation::Exec
        | TaskOperation::Run => {
            restore_completed_management(ctx, task, client, history, &current, limits).await
        }
        _ => Err(TaskError::operation(TaskStoreError::Complete)),
    }
}

async fn restore_completed_management(
    ctx: &Ctx,
    task: &TaskRun,
    client: &NamedHostClient,
    history: &History,
    current: &TaskRecord,
    limits: &SandboxLimits,
) -> Result<(), TaskError> {
    let evidence = current
        .server_events
        .iter()
        .rev()
        .find_map(|event| match event.evidence.as_ref() {
            Some(
                evidence @ (TaskEvidence::Selected { .. }
                | TaskEvidence::Stopped { .. }
                | TaskEvidence::ExecExit { .. }),
            ) if event.state == TaskState::Completed => Some(evidence.clone()),
            _ => None,
        })
        .ok_or_else(|| TaskError::operation(TaskStoreError::Conflict))?;
    if let Some(name) = current.descriptor.target.workload.as_ref() {
        let route = client
            .workload_route(Some(&history.host), name)
            .await
            .map_err(TaskError::operation)?;
        if route.endpoint != history.endpoint || route.task_scope() != history.scope {
            return Err(TaskError::operation(TaskStoreError::Conflict));
        }
        match &evidence {
            TaskEvidence::Selected { id, .. } => {
                let info = route
                    .session
                    .provider
                    .get(id.clone())
                    .await
                    .map_err(TaskError::operation)?
                    .info();
                if info.id != id.as_str()
                    || info.name().map_err(TaskError::operation)?.as_ref() != Some(name)
                    || route.saved.as_ref().is_some_and(|saved| &saved.id != id)
                {
                    return Err(TaskError::operation(TaskStoreError::Conflict));
                }
                client
                    .save_workload_route(&route, name.clone(), id.clone())
                    .await
                    .map_err(TaskError::operation)?;
            }
            TaskEvidence::Stopped { id, .. } => {
                if let Some(saved) = route.saved.as_ref().filter(|saved| &saved.id == id) {
                    client
                        .forget_workload_route(saved)
                        .await
                        .map_err(TaskError::operation)?;
                }
                if current
                    .client_events
                    .last()
                    .is_some_and(|event| event.reason == Some(TaskReason::CleanupPending))
                {
                    resume_closed_cleanup(ctx, history, name, task.id(), limits).await?;
                }
            }
            _ => {}
        }
    }
    task.event(
        ctx,
        TaskStep::Complete,
        TaskState::Completed,
        Some(evidence),
        None,
    )
    .await
    .map_err(TaskError::operation)?;
    task.sync().await.map_err(TaskError::operation)?;
    Ok(())
}

async fn recover_completed_read(
    ctx: &Ctx,
    parent: &TaskRun,
    history: &History,
    current: TaskRecord,
    action: TaskRecovery,
    limits: &SandboxLimits,
) -> Result<(), TaskError> {
    if action == TaskRecovery::Cancel {
        return Err(TaskError::operation(TaskStoreError::Complete));
    }
    let input = current
        .client_events
        .iter()
        .rev()
        .find_map(|event| match event.evidence.as_ref() {
            Some(evidence @ (TaskEvidence::SandboxList | TaskEvidence::WorkloadRoot { .. })) => {
                Some(evidence.clone())
            }
            _ => None,
        })
        .ok_or_else(|| TaskError::operation(TaskStoreError::Complete))?;
    let child = begin(
        ctx,
        history,
        current.descriptor.target.workload.as_ref(),
        current.descriptor.operation,
        Some(parent.id().clone()),
    )
    .await?;
    let task = child
        .get::<TaskRun>()
        .ok_or_else(|| TaskError::operation(TaskStoreError::Missing))?;
    task.event(ctx, TaskStep::Read, TaskState::Running, Some(input), None)
        .await
        .map_err(TaskError::operation)?;
    task.sync().await.map_err(TaskError::operation)?;
    let client = super::hosts::client(&child, limits)
        .await
        .map_err(TaskError::operation)?;
    Box::pin(recover_operation(
        &child, &task, &client, history, action, limits,
    ))
    .await?;
    task.sync().await.map_err(TaskError::operation)?;
    parent
        .event(ctx, TaskStep::Complete, TaskState::Completed, None, None)
        .await
        .map_err(TaskError::operation)?;
    parent.sync().await.map_err(TaskError::operation)?;
    Ok(())
}

async fn restore_confirmed_selection(
    ctx: &Ctx,
    task: &TaskRun,
    client: &NamedHostClient,
    history: &History,
    current: &TaskRecord,
    action: TaskRecovery,
    limits: &SandboxLimits,
) -> Result<(), TaskError> {
    use crate::shared::guest_deploy::{WorkloadReceipt, WorkloadStatus};

    let conflict = || TaskError::operation(TaskStoreError::Conflict);
    let name = current
        .descriptor
        .target
        .workload
        .as_ref()
        .ok_or_else(conflict)?;
    let (id, address) = current
        .server_events
        .iter()
        .rev()
        .find_map(|event| match event.evidence.as_ref() {
            Some(TaskEvidence::Selected { id, address }) => Some((id, address)),
            _ => None,
        })
        .ok_or_else(conflict)?;
    let receipt = current
        .server_events
        .iter()
        .rev()
        .find_map(|event| match event.evidence.as_ref() {
            Some(TaskEvidence::Receipt { receipt } | TaskEvidence::Provider { receipt, .. }) => {
                Some(receipt.to_string())
            }
            Some(TaskEvidence::NativeReceipt { receipt }) => Some(receipt.clone()),
            _ => None,
        })
        .ok_or_else(conflict)?;
    let route = client
        .workload_route(Some(&history.host), name)
        .await
        .map_err(TaskError::operation)?;
    if route.endpoint != history.endpoint {
        return Err(conflict());
    }
    let status = route
        .session
        .provider
        .workload_status(WorkloadReceipt::new(receipt))
        .await
        .map_err(TaskError::operation)?;
    if !matches!(status, WorkloadStatus::Ready(result) if &result.id == id && &result.service_address == address)
    {
        return Err(conflict());
    }
    client
        .save_workload_route(&route, name.clone(), id.clone())
        .await
        .map_err(TaskError::operation)?;
    if address.is_some() && action != TaskRecovery::Cancel {
        resume_closed_cleanup(ctx, history, name, task.id(), limits).await?;
    }
    task.event(
        ctx,
        TaskStep::Complete,
        TaskState::Completed,
        Some(TaskEvidence::Selected {
            id: id.clone(),
            address: address.clone(),
        }),
        None,
    )
    .await
    .map_err(TaskError::operation)?;
    task.sync().await.map_err(TaskError::operation)?;
    Ok(())
}

async fn resume_closed_cleanup(
    ctx: &Ctx,
    history: &History,
    name: &SlaveName,
    parent: &TaskId,
    limits: &SandboxLimits,
) -> Result<(), TaskError> {
    let cleanup = begin(
        ctx,
        history,
        Some(name),
        TaskOperation::Cleanup,
        Some(parent.clone()),
    )
    .await?;
    super::deploy::install_worker_deployer(&cleanup, limits);
    let client = super::hosts::client(&cleanup, limits)
        .await
        .map_err(TaskError::operation)?;
    let result =
        crate::native::workload::cleanup_worker(&cleanup, &client, &history.host, name, None)
            .await
            .map(|_| ())
            .map_err(TaskError::operation);
    complete_result(&cleanup, result).await
}

async fn recover_operation(
    ctx: &Ctx,
    task: &TaskRun,
    client: &NamedHostClient,
    history: &History,
    action: TaskRecovery,
    limits: &SandboxLimits,
) -> Result<(), TaskError> {
    let current = task.current().await.map_err(TaskError::operation)?;
    let unstarted = current.remote.is_none()
        && current.client_events.iter().all(|event| {
            event.step == TaskStep::RecordIntent
                || event.reason == Some(TaskReason::CancelRequested)
        });
    if action == TaskRecovery::Cancel && unstarted {
        task.event(ctx, TaskStep::Complete, TaskState::Canceled, None, None)
            .await
            .map_err(TaskError::operation)?;
        return Ok(());
    }
    if action != TaskRecovery::Cancel
        && current
            .client_events
            .iter()
            .any(|event| event.evidence == Some(TaskEvidence::SandboxList))
    {
        task.event(
            ctx,
            TaskStep::Read,
            TaskState::Recovering,
            Some(TaskEvidence::SandboxList),
            None,
        )
        .await
        .map_err(TaskError::operation)?;
        task.sync().await.map_err(TaskError::operation)?;
        let result = client.list(&history.host).await;
        if let Ok(sandboxes) = &result {
            for sandbox in sandboxes {
                println!("{} {} {:?}", sandbox.id, sandbox.driver, sandbox.state);
            }
        }
        let (state, reason) = match result {
            Ok(_) => (TaskState::Completed, None),
            Err(_) => (TaskState::Blocked, Some(TaskReason::RemoteUnavailable)),
        };
        task.event(ctx, TaskStep::Complete, state, None, reason)
            .await
            .map_err(TaskError::operation)?;
        return result.map(|_| ()).map_err(TaskError::operation);
    }
    if action != TaskRecovery::Cancel && current.descriptor.operation == TaskOperation::Fetch {
        if let Some((name, selected)) =
            current.descriptor.target.workload.as_ref().zip(
                current.client_events.iter().rev().find_map(|event| {
                    match event.evidence.as_ref() {
                        Some(TaskEvidence::WorkloadRoot { selected }) => Some(selected),
                        _ => None,
                    }
                }),
            )
        {
            return replay_root_fetch(ctx, task, client, history, name, selected).await;
        }
    }
    crate::native::workload::recover_worker_task(
        ctx,
        task,
        client,
        &history.host,
        history.endpoint.as_ref(),
        action,
        limits,
    )
    .await
    .map_err(TaskError::operation)
}

async fn replay_root_fetch(
    ctx: &Ctx,
    task: &TaskRun,
    client: &NamedHostClient,
    history: &History,
    name: &SlaveName,
    selected: &crate::shared::ids::SandboxId,
) -> Result<(), TaskError> {
    task.event(
        ctx,
        TaskStep::Read,
        TaskState::Recovering,
        Some(TaskEvidence::WorkloadRoot {
            selected: selected.clone(),
        }),
        None,
    )
    .await
    .map_err(TaskError::operation)?;
    task.sync().await.map_err(TaskError::operation)?;
    let result = match client
        .workload_fetch_root(&history.host, name, selected, &history.scope)
        .await
    {
        Ok(response) => {
            super::deploy::write_workload_response(
                &foundation_tasks::TaskContext::new(ctx.clone()),
                response,
            )
            .await
        }
        Err(error) => Err(TaskError::operation(error)),
    };
    let (state, reason) = if result.is_ok() {
        (TaskState::Completed, None)
    } else {
        (TaskState::Blocked, Some(TaskReason::RequestFailed))
    };
    task.event(ctx, TaskStep::Complete, state, None, reason)
        .await
        .map_err(TaskError::operation)?;
    result
}

async fn release_claim(
    history: &History,
    task: TaskRun,
    current: &TaskRecord,
    claim: &TaskId,
) -> Result<(), TaskError> {
    if let (Some(provider), Some(snapshot)) = (&history.remote, &current.remote) {
        provider
            .task_history_release(TaskHistoryReleaseRequest {
                id: task.id().clone(),
                expected_revision: snapshot.revision,
                claim: claim.clone(),
            })
            .await
            .map_err(TaskError::operation)?;
        task.sync().await.map_err(TaskError::operation)?;
    }
    task.release_intent(claim)
        .await
        .map_err(TaskError::operation)
}

fn parse_enum<T: serde::de::DeserializeOwned>(input: String) -> Result<T, TaskError> {
    serde_json::from_value(serde_json::Value::String(input)).map_err(TaskError::operation)
}
