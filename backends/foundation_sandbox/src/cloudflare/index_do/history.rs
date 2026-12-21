//! Store authenticated task history in the project index Durable Object.

use super::*;
use crate::shared::cloudflare::workload::{WorkloadOwner, WORKLOAD_OWNER_HEADER};
use crate::shared::control::authorize;
use crate::shared::control::history::{
    timestamp_ms, HistoryAuthority, HistoryCall, HistoryRecord, RemoteAction, RemoteOutcome,
    RemoteTarget,
};
use crate::shared::rpc::sandbox::procedure;
use crate::shared::task_history::{
    TaskCaller, TaskDescriptor, TaskEvidence, TaskHistoryPage, TaskHistoryQuery,
    TaskHistoryRecoverRequest, TaskHistoryReleaseRequest, TaskHistorySnapshot,
    TaskHistorySyncRequest, TaskHistorySyncResponse, TaskId, TaskOperation, TaskReason, TaskScope,
    TaskState, TaskStep,
};
use crate::shared::Secret;

pub(super) const MUTATION_PATH: &str = "/index-task-history";
pub(super) const ACTION_PATH: &str = "/index-task-action";

#[derive(serde::Serialize, serde::Deserialize)]
struct ActionRequest {
    call: HistoryCall,
    owner: WorkloadOwner,
    target: RemoteTarget,
    outcome: RemoteOutcome,
}

#[derive(Clone)]
pub(crate) struct WorkerActionContext {
    pub(crate) index: Arc<WorkerSandboxIndex>,
    pub(crate) owner: WorkloadOwner,
}

pub(crate) struct WorkerOperation {
    context: WorkerActionContext,
    call: HistoryCall,
    target: RemoteTarget,
}

impl WorkerActionContext {
    pub(crate) async fn begin(
        &self,
        call: HistoryCall,
        target: RemoteTarget,
    ) -> SandboxResult<WorkerOperation> {
        let operation = WorkerOperation {
            context: self.clone(),
            call,
            target,
        };
        operation.record(RemoteOutcome::Begin).await?;
        Ok(operation)
    }
}

impl WorkerOperation {
    pub(crate) async fn record(&self, outcome: RemoteOutcome) -> SandboxResult<()> {
        let body = serde_json::to_vec(&ActionRequest {
            call: self.call.clone(),
            owner: self.context.owner.clone(),
            target: self.target.clone(),
            outcome,
        })
        .map_err(|_| SandboxError::StreamLost)?;
        self.context
            .index
            .send(worker::Method::Post, ACTION_PATH.into(), Some(body), None)
            .await
    }
}

#[derive(serde::Serialize, serde::Deserialize)]
pub(crate) enum HistoryMutation {
    StageIntent,
    Staged(Option<crate::shared::worker_workload::WorkerPublicationDestination>),
    SelectIntent,
    Selected {
        id: SandboxId,
        address: Option<String>,
    },
    SelectionUnconfirmed,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct MutationRequest {
    task: HistoryCall,
    owner: WorkloadOwner,
    workload: SlaveName,
    receipt: SandboxId,
    mutation: HistoryMutation,
}

pub(super) fn is_history_path(path: &str) -> bool {
    matches!(
        path,
        procedure::TASK_HISTORY_SYNC
            | procedure::TASK_HISTORY_LIST
            | procedure::TASK_HISTORY_RECOVER
            | procedure::TASK_HISTORY_RELEASE
    )
}

impl SandboxIndexObject {
    pub(super) async fn dispatch_task_action(
        &self,
        mut request: worker::Request,
    ) -> worker::Result<worker::Response> {
        if request.method() != worker::Method::Post {
            return worker::Response::error("method not allowed", 405);
        }
        let body = match read_bounded_body(&mut request, self.limits.max_message_bytes).await {
            Ok(body) => body,
            Err(error) => return self.error_response(&request, error.current_context().clone()),
        };
        let ActionRequest {
            call,
            owner,
            target,
            outcome,
        } = serde_json::from_slice(&body)?;
        let personal = super::super::personal_host_binding(&self.env)?
            .ok_or_else(|| worker::Error::RustError("missing personal plane bindings".into()))?;
        let caller = if super::super::sandbox_do::personal_access(&self.env) {
            TaskCaller::Access {
                email: personal.owner().into(),
            }
        } else {
            TaskCaller::TokenOwner
        };
        let service = match self.history_service_for(owner, caller, personal) {
            Ok(service) => service,
            Err(error) => return self.error_response(&request, error.current_context().clone()),
        };
        let now = timestamp_ms(&self.ctx);
        if let Err(error) = service
            .update(&call.id, None, |record| {
                record.apply_remote_action(&call, &target, outcome, now)
            })
            .await
        {
            return self.error_response(&request, error.current_context().clone());
        }
        Ok(worker::Response::empty()?.with_status(204))
    }

    pub(super) async fn list_history(
        &self,
        request: &worker::Request,
        outcome: RemoteOutcome,
    ) -> SandboxResult<()> {
        let parts = simple_request(request, &[]).map_err(|error| index_error(&error))?;
        let Some(call) = HistoryCall::from_headers(&parts.headers)? else {
            return Ok(());
        };
        let service = self.history_service(request)?;
        let target = RemoteTarget {
            action: RemoteAction::List,
            workload: None,
            resource: None,
        };
        service
            .update(&call.id, None, |record| {
                record.apply_remote_action(&call, &target, outcome, timestamp_ms(&self.ctx))
            })
            .await
    }

    pub(super) async fn history_rpc(
        &self,
        mut request: worker::Request,
    ) -> worker::Result<worker::Response> {
        let service = match self.history_service(&request) {
            Ok(service) => service,
            Err(error) => return self.error_response(&request, error.current_context().clone()),
        };
        let body = match read_bounded_body(&mut request, self.limits.max_message_bytes).await {
            Ok(body) => body,
            Err(error) => return self.error_response(&request, error.current_context().clone()),
        };
        let mut router = foundation_connectrpc::Router::new();
        register_sandbox_service(&mut router, Arc::new(service));
        let response = dispatch_streaming(
            self.ctx.clone(),
            &router.into_handler(),
            simple_request(&request, &body)?,
            1,
            None,
            CancelSignal::default(),
        )
        .await;
        worker_response(response)
    }

    pub(super) fn history_service(
        &self,
        request: &worker::Request,
    ) -> SandboxResult<HistoryService> {
        let plane = self
            .env
            .var(HOST_IDENTITY_BINDING)
            .map_err(|error| index_error(&error))?
            .to_string()
            .parse::<HostIdentity>()?;
        let personal = super::super::personal_host_binding(&self.env)
            .map_err(|error| index_error(&error))?
            .ok_or(SandboxError::HostNotConfigured)?;
        let (caller, owner) = if super::super::sandbox_do::personal_access(&self.env) {
            let header = request
                .headers()
                .get(WORKLOAD_OWNER_HEADER)
                .map_err(|error| index_error(&error))?;
            let owner = WorkloadOwner::from_private_header(&plane, header.as_deref())?;
            let caller = TaskCaller::Access {
                email: personal.owner().into(),
            };
            (caller, owner)
        } else {
            let secret = Secret::new(
                self.env
                    .secret(super::super::SANDBOX_TOKEN_SECRET)
                    .map_err(|error| index_error(&error))?
                    .to_string(),
            );
            let header = request
                .headers()
                .get("authorization")
                .map_err(|error| index_error(&error))?;
            authorize(header.as_deref(), &secret)?;
            (
                TaskCaller::TokenOwner,
                WorkloadOwner::from_bearer(plane.clone(), &secret),
            )
        };
        self.history_service_for(owner, caller, personal)
    }

    fn history_service_for(
        &self,
        owner: WorkloadOwner,
        caller: TaskCaller,
        personal: crate::shared::personal_host::PersonalHostKey,
    ) -> SandboxResult<HistoryService> {
        let plane = self
            .env
            .var(HOST_IDENTITY_BINDING)
            .map_err(|error| index_error(&error))?
            .to_string()
            .parse::<HostIdentity>()?;
        if owner.project() != &plane {
            return Err(SandboxError::Unauthorized.into());
        }
        let subject = owner
            .fingerprint()
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        Ok(HistoryService {
            storage: SendWrapper::new(self.state.storage()),
            writes: self.writes.clone(),
            authority: HistoryAuthority {
                scope: TaskScope {
                    plane,
                    personal: Some(personal),
                    caller,
                },
                subject,
            },
            limits: self.limits.clone(),
        })
    }

    pub(super) async fn mutate_history(
        &self,
        mut request: worker::Request,
    ) -> worker::Result<worker::Response> {
        if request.method() != worker::Method::Post {
            return worker::Response::error("method not allowed", 405);
        }
        let body = match read_bounded_body(&mut request, self.limits.max_message_bytes).await {
            Ok(body) => body,
            Err(error) => return self.error_response(&request, error.current_context().clone()),
        };
        let input: MutationRequest = serde_json::from_slice(&body)?;
        let personal = super::super::personal_host_binding(&self.env)?
            .ok_or_else(|| worker::Error::RustError("missing personal plane bindings".into()))?;
        let caller = if super::super::sandbox_do::personal_access(&self.env) {
            TaskCaller::Access {
                email: personal.owner().into(),
            }
        } else {
            TaskCaller::TokenOwner
        };
        let service = match self.history_service_for(input.owner, caller, personal) {
            Ok(service) => service,
            Err(error) => return self.error_response(&request, error.current_context().clone()),
        };
        let now = timestamp_ms(&self.ctx);
        let result = service
            .update(&input.task.id, None, |record| {
                if let HistoryMutation::Selected { id, address } = input.mutation {
                    if record.snapshot().descriptor.target.workload.as_ref()
                        != Some(&input.workload)
                    {
                        return Err(SandboxError::Unauthorized.into());
                    }
                    return record.confirm_selection(
                        &input.task,
                        input.receipt.as_str(),
                        now,
                        id,
                        address,
                    );
                }
                record.confirm_call(
                    &input.task,
                    &[TaskOperation::Deploy, TaskOperation::Replace],
                    &input.workload,
                )?;
                if matches!(input.mutation, HistoryMutation::StageIntent) {
                    return record.reserve_receipt(
                        now,
                        TaskEvidence::Receipt {
                            receipt: input.receipt,
                        },
                        input.task.metadata(),
                    );
                }
                record.confirm_receipt(input.receipt.as_str())?;
                let (step, state, evidence, reason) = match input.mutation {
                    HistoryMutation::StageIntent => unreachable!("intent handled before step"),
                    HistoryMutation::Staged(destination) => (
                        TaskStep::Stage,
                        TaskState::Waiting,
                        Some(match destination {
                            Some(destination) => TaskEvidence::Provider {
                                receipt: input.receipt,
                                destination,
                                publication: None,
                            },
                            None => TaskEvidence::Receipt {
                                receipt: input.receipt,
                            },
                        }),
                        None,
                    ),
                    HistoryMutation::SelectIntent => (
                        TaskStep::Select,
                        TaskState::Running,
                        Some(TaskEvidence::Receipt {
                            receipt: input.receipt,
                        }),
                        None,
                    ),
                    HistoryMutation::Selected { .. } => {
                        unreachable!("selection handled before step")
                    }
                    HistoryMutation::SelectionUnconfirmed => (
                        TaskStep::Reconcile,
                        TaskState::Blocked,
                        None,
                        Some(TaskReason::ProviderOutcomeUnknown),
                    ),
                };
                if state == TaskState::Running {
                    record.record_with_metadata(
                        now,
                        step,
                        state,
                        evidence,
                        reason,
                        input.task.metadata(),
                    )
                } else {
                    record.record(now, step, state, evidence, reason)
                }
            })
            .await;
        if let Err(error) = result {
            return self.error_response(&request, error.current_context().clone());
        }
        Ok(worker::Response::empty()?.with_status(204))
    }
}

pub(super) struct HistoryService {
    storage: SendWrapper<worker::Storage>,
    writes: Arc<futures::lock::Mutex<()>>,
    authority: HistoryAuthority,
    limits: SandboxLimits,
}

impl HistoryService {
    fn prefix(&self) -> String {
        format!("history:{}:", self.authority.subject)
    }

    async fn update<T>(
        &self,
        id: &TaskId,
        initial: Option<TaskDescriptor>,
        update: impl FnOnce(&mut HistoryRecord) -> SandboxResult<T>,
    ) -> SandboxResult<T> {
        let _write = self.writes.lock().await;
        self.update_locked(id, initial, update).await
    }

    pub(super) async fn update_locked<T>(
        &self,
        id: &TaskId,
        initial: Option<TaskDescriptor>,
        update: impl FnOnce(&mut HistoryRecord) -> SandboxResult<T>,
    ) -> SandboxResult<T> {
        let key = format!("{}{id}", self.prefix());
        let saved: Option<HistoryRecord> = self
            .storage
            .get(&key)
            .await
            .map_err(|error| index_error(&error))?;
        let created = saved.is_none();
        let mut record = match saved {
            Some(record) => record,
            None => HistoryRecord::new(initial.ok_or_else(missing)?, self.authority.clone())?,
        };
        record.authorize(&self.authority)?;
        let previous = record.snapshot().revision;
        let result = update(&mut record)?;
        if created || previous != record.snapshot().revision {
            self.storage
                .put(&key, &record)
                .await
                .map_err(|error| index_error(&error))?;
        }
        Ok(result)
    }

    async fn list(&self, query: TaskHistoryQuery) -> SandboxResult<TaskHistoryPage> {
        let prefix = self.prefix();
        let limit = usize::from(query.limit).clamp(1, self.limits.max_task_history_window.max(1));
        let mut start = query.after.map(|after| format!("{prefix}{after}:"));
        let mut tasks = Vec::new();
        loop {
            let mut options = worker::ListOptions::new().prefix(&prefix).limit(limit + 1);
            if let Some(start) = start.as_deref() {
                options = options.start(start);
            }
            let rows = self
                .storage
                .list_with_options(options)
                .await
                .map_err(|error| index_error(&error))?;
            let values = rows.values();
            loop {
                let value = values.next().map_err(|_| missing())?;
                if value.done() {
                    break;
                }
                let record: HistoryRecord = serde_wasm_bindgen::from_value(value.value())
                    .map_err(|error| index_error(&worker::Error::from(error.to_string())))?;
                record.authorize(&self.authority)?;
                let snapshot = record.snapshot();
                start = Some(format!("{prefix}{}:", snapshot.descriptor.id));
                if query
                    .workload
                    .as_ref()
                    .is_some_and(|name| snapshot.descriptor.target.workload.as_ref() != Some(name))
                {
                    continue;
                }
                if tasks.len() == limit {
                    let next = tasks
                        .last()
                        .map(|row: &TaskHistorySnapshot| row.descriptor.id.clone());
                    return Ok(TaskHistoryPage { tasks, next });
                }
                tasks.push(snapshot.clone());
            }
            if (rows.size() as usize) < limit + 1 {
                return Ok(TaskHistoryPage { tasks, next: None });
            }
        }
    }

    fn response<T>(
        &self,
        result: impl std::future::Future<Output = SandboxResult<T>>,
    ) -> impl std::future::Future<Output = ConnectResult<Response<T>>> + Send {
        let result = SendWrapper::new(result);
        let maximum = self.limits.max_error_message;
        async move {
            result
                .await
                .map(Response::new)
                .map_err(|error| error.current_context().to_connect(maximum).into())
        }
    }
}

impl SandboxService for HistoryService {
    async fn task_history_sync(
        &self,
        _ctx: RpcCtx,
        request: Request<TaskHistorySyncRequest>,
    ) -> ConnectResult<Response<TaskHistorySyncResponse>> {
        let input = request.into_message();
        self.response(self.update(&input.id, input.initial.clone(), |record| {
            record.synchronize(&input, self.limits.max_task_history_window)
        }))
        .await
    }

    async fn task_history_list(
        &self,
        _ctx: RpcCtx,
        request: Request<TaskHistoryQuery>,
    ) -> ConnectResult<Response<TaskHistoryPage>> {
        self.response(self.list(request.into_message())).await
    }

    async fn task_history_recover(
        &self,
        ctx: RpcCtx,
        request: Request<TaskHistoryRecoverRequest>,
    ) -> ConnectResult<Response<TaskHistorySnapshot>> {
        let input = request.into_message();
        self.response(self.update(&input.id, None, |record| {
            record.recover(&input, timestamp_ms(&ctx.ctx)).cloned()
        }))
        .await
    }

    async fn task_history_release(
        &self,
        ctx: RpcCtx,
        request: Request<TaskHistoryReleaseRequest>,
    ) -> ConnectResult<Response<TaskHistorySnapshot>> {
        let input = request.into_message();
        self.response(self.update(&input.id, None, |record| {
            record.release(&input, timestamp_ms(&ctx.ctx)).cloned()
        }))
        .await
    }
}

fn missing() -> foundation_errstacks::ErrorTrace<SandboxError> {
    SandboxError::NotFound {
        what: "task".into(),
    }
    .into()
}

impl WorkerSandboxIndex {
    pub(crate) async fn record_workload_task(
        &self,
        task: &HistoryCall,
        owner: &WorkloadOwner,
        workload: &SlaveName,
        receipt: &SandboxId,
        mutation: HistoryMutation,
    ) -> SandboxResult<()> {
        let body = serde_json::to_vec(&MutationRequest {
            task: task.clone(),
            owner: owner.clone(),
            workload: workload.clone(),
            receipt: receipt.clone(),
            mutation,
        })
        .map_err(|_| SandboxError::StreamLost)?;
        self.send(worker::Method::Post, MUTATION_PATH.into(), Some(body), None)
            .await
    }
}
