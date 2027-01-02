//! Keeps publication cleanup authority in the same index as selection.

use super::*;
use crate::shared::cloudflare::workload::{
    classify_worker_cleanup_reservation, WorkerCandidate, WorkerCleanupDisposition, WorkloadOwner,
    WORKLOAD_OWNER_HEADER,
};
use crate::shared::control::authorize;
use crate::shared::control::history::{timestamp_ms, HistoryCall};
use crate::shared::rpc::messages::Empty;
use crate::shared::task_history::{TaskEvidence, TaskReason, TaskState, TaskStep, TASK_ID_HEADER};
use crate::shared::worker_workload::{
    WorkerCleanupAck, WorkerCleanupBatch, WorkerCleanupCandidate, WorkerCleanupRequest,
    WorkerPublicationDestination,
};
use crate::shared::Secret;

pub(super) const MUTATION_PATH: &str = "/index-worker-publication/";
pub(super) const CLAIM_PATH: &str = "/ewe.sandbox.control.v1.SandboxService/WorkerCleanupClaim";
pub(super) const ACK_PATH: &str = "/ewe.sandbox.control.v1.SandboxService/WorkerCleanupAck";

#[derive(serde::Serialize, serde::Deserialize)]
pub(super) enum Mutation {
    Reserve(Reservation),
    Retire {
        name: SlaveName,
        owner: Option<WorkloadOwner>,
    },
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub(super) struct Reservation {
    name: SlaveName,
    owner: WorkloadOwner,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    script_name: Option<String>,
    destination: WorkerPublicationDestination,
    retired: bool,
}

const RESERVATION_PREFIX: &str = "worker-publication:";

fn prefix(name: &SlaveName) -> String {
    format!("{RESERVATION_PREFIX}{name}:")
}

pub(super) fn key(name: &SlaveName, id: &str) -> String {
    format!("{}{id}", prefix(name))
}

pub(super) async fn reservation(
    storage: &worker::Storage,
    name: &SlaveName,
    id: &str,
) -> worker::Result<Option<Reservation>> {
    storage.get(&key(name, id)).await
}

impl Reservation {
    pub(super) fn can_select(&self, info: &SandboxInfo) -> bool {
        !self.retired && info.labels.get("ewe.worker-address") == Some(&self.destination.address)
    }

    pub(super) fn retire(&mut self) {
        self.retired = true;
    }
}

fn is_selected(records: &[SandboxInfo], name: &SlaveName, id: &SandboxId) -> SandboxResult<bool> {
    for info in records {
        if info.id == id.as_str() && info.name()?.as_ref() == Some(name) {
            return Ok(true);
        }
    }
    Ok(false)
}

impl SandboxIndexObject {
    pub(super) async fn mutate_worker_publication(
        &self,
        mut request: worker::Request,
        receipt: SandboxId,
    ) -> worker::Result<worker::Response> {
        let body = match read_bounded_body(&mut request, self.limits.max_message_bytes).await {
            Ok(body) => body,
            Err(error) => return self.error_response(&request, error.current_context().clone()),
        };
        let mutation: Mutation = serde_json::from_slice(&body)?;
        let _write = self.writes.lock().await;
        let storage = self.state.storage();
        let status = match mutation {
            Mutation::Reserve(value) => {
                let expected = super::super::worker_destination(
                    &self.env,
                    value.owner.project(),
                    &receipt,
                    value.script_name.as_deref(),
                )
                .map_err(super::super::worker_error_from_sandbox)?;
                let path = key(&value.name, receipt.as_str());
                let rows = storage
                    .list_with_options(worker::ListOptions::new().prefix(&prefix(&value.name)))
                    .await?;
                let script_conflict = if value.script_name.is_some() {
                    let all_rows = storage
                        .list_with_options(worker::ListOptions::new().prefix(RESERVATION_PREFIX))
                        .await?;
                    let mut conflict = false;
                    let all_keys = all_rows.keys();
                    loop {
                        let entry = all_keys.next().map_err(|_| {
                            worker::Error::RustError("cannot iterate worker reservations".into())
                        })?;
                        if entry.done() {
                            break;
                        }
                        let row_key = entry.value().as_string().ok_or_else(|| {
                            worker::Error::RustError("invalid worker reservation key".into())
                        })?;
                        let existing: Reservation =
                            serde_wasm_bindgen::from_value(all_rows.get(&row_key.into()))?;
                        if existing.destination.script == value.destination.script
                            && (existing.name != value.name || existing.owner != value.owner)
                        {
                            conflict = true;
                            break;
                        }
                    }
                    conflict
                } else {
                    false
                };
                if value.retired
                    || value.destination != expected
                    || script_conflict
                    || storage.get::<Reservation>(&path).await?.is_some()
                    || rows.size() as usize >= self.limits.max_workload_receipts
                {
                    409
                } else {
                    storage.put(&path, value).await?;
                    204
                }
            }
            Mutation::Retire { name, owner } => {
                let path = key(&name, receipt.as_str());
                let selected = is_selected(&self.list().await?.sandboxes, &name, &receipt)
                    .map_err(super::super::worker_error_from_sandbox)?;
                match storage.get::<Reservation>(&path).await? {
                    Some(value) if owner.as_ref().is_some_and(|caller| caller != &value.owner) => {
                        403
                    }
                    // Stop can retire the selected generation or retry a
                    // retirement. It cannot abandon an unselected upload.
                    Some(value) if !selected && owner.is_some() && !value.retired => 409,
                    Some(mut value) if owner.is_some() || !selected => {
                        value.retire();
                        storage.put(&path, value).await?;
                        if selected {
                            storage.delete(&format!("{RECORD_PREFIX}{receipt}")).await?;
                        }
                        204
                    }
                    Some(_) => 409,
                    None if !selected => 204,
                    None => 409,
                }
            }
        };
        Ok(worker::Response::empty()?.with_status(status))
    }

    pub(super) async fn worker_cleanup_rpc(
        &self,
        mut request: worker::Request,
    ) -> worker::Result<worker::Response> {
        let project = self
            .env
            .var(HOST_IDENTITY_BINDING)?
            .to_string()
            .parse::<HostIdentity>()
            .map_err(|error| worker::Error::RustError(error.to_string()))?;
        let owner = if super::super::sandbox_do::personal_access(&self.env) {
            WorkloadOwner::from_private_header(
                &project,
                request.headers().get(WORKLOAD_OWNER_HEADER)?.as_deref(),
            )
        } else {
            let secret = Secret::new(
                self.env
                    .secret(super::super::SANDBOX_TOKEN_SECRET)?
                    .to_string(),
            );
            authorize(request.headers().get("authorization")?.as_deref(), &secret)
                .map(|()| WorkloadOwner::from_bearer(project, &secret))
        };
        let owner = match owner {
            Ok(owner) => owner,
            Err(error) => return self.error_response(&request, error.current_context().clone()),
        };
        let history = if request.headers().has(TASK_ID_HEADER)? {
            match self.history_service(&request) {
                Ok(service) => Some(service),
                Err(error) => {
                    return self.error_response(&request, error.current_context().clone())
                }
            }
        } else {
            None
        };
        let mut router = foundation_connectrpc::Router::new();
        register_sandbox_service(
            &mut router,
            Arc::new(CleanupService {
                storage: SendWrapper::new(self.state.storage()),
                writes: self.writes.clone(),
                owner,
                history,
                limits: self.limits.clone(),
            }),
        );
        let body = match read_bounded_body(&mut request, self.limits.max_message_bytes).await {
            Ok(body) => body,
            Err(error) => return self.error_response(&request, error.current_context().clone()),
        };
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
}

struct CleanupService {
    storage: SendWrapper<worker::Storage>,
    writes: Arc<futures::lock::Mutex<()>>,
    owner: WorkloadOwner,
    history: Option<history::HistoryService>,
    limits: SandboxLimits,
}

impl CleanupService {
    async fn selected(&self, name: &SlaveName, id: &SandboxId) -> SandboxResult<bool> {
        let rows = self
            .storage
            .list_with_options(worker::ListOptions::new().prefix(RECORD_PREFIX))
            .await
            .map_err(|error| index_error(&error))?;
        is_selected(
            &records(&rows).map_err(|error| index_error(&error))?,
            name,
            id,
        )
    }

    async fn claim(
        &self,
        ctx: RpcCtx,
        input: WorkerCleanupRequest,
    ) -> SandboxResult<WorkerCleanupBatch> {
        let _write = self.writes.lock().await;
        let recovery = self.history.as_ref().zip(HistoryCall::from_rpc(&ctx)?);
        let canceled = if let Some((history, call)) = &recovery {
            history
                .update_locked(&call.id, None, |record| {
                    record.authorize_cleanup(call, &input.name, input.abandon.as_ref(), false)
                })
                .await?
        } else {
            false
        };
        if let Some(id) = input.abandon.as_ref() {
            let mut saved = reservation(&self.storage, &input.name, id.as_str())
                .await
                .map_err(|error| index_error(&error))?
                .filter(|saved| saved.owner == self.owner)
                .ok_or(SandboxError::Unauthorized)?;
            if self.selected(&input.name, id).await? {
                return Err(SandboxError::Unauthorized.into());
            }
            if canceled {
                if let Some((history, call)) = &recovery {
                    history
                        .update_locked(&call.id, None, |record| {
                            record.record(
                                timestamp_ms(&ctx.ctx),
                                TaskStep::Cleanup,
                                TaskState::Recovering,
                                Some(TaskEvidence::Receipt {
                                    receipt: id.clone(),
                                }),
                                Some(TaskReason::CancelRequested),
                            )
                        })
                        .await?;
                }
            }
            saved.retire();
            self.storage
                .put(&key(&input.name, id.as_str()), saved)
                .await
                .map_err(|error| index_error(&error))?;
        }
        let prefix = prefix(&input.name);
        let rows = self
            .storage
            .list_with_options(worker::ListOptions::new().prefix(&prefix))
            .await
            .map_err(|error| index_error(&error))?;
        let index = self
            .storage
            .list_with_options(worker::ListOptions::new().prefix(RECORD_PREFIX))
            .await
            .map_err(|error| index_error(&error))?;
        let selected = records(&index).map_err(|error| index_error(&error))?;
        let mut entries = Vec::new();
        let keys = rows.keys();
        loop {
            let entry = keys.next().map_err(|_| SandboxError::StreamLost)?;
            if entry.done() {
                break;
            }
            let path = entry.value().as_string().ok_or(SandboxError::StreamLost)?;
            let id: SandboxId = path
                .strip_prefix(&prefix)
                .ok_or(SandboxError::StreamLost)?
                .parse()?;
            let saved: Reservation = serde_wasm_bindgen::from_value(rows.get(&path.clone().into()))
                .map_err(|_| SandboxError::StreamLost)?;
            entries.push((path, id, saved));
        }
        let mut active_scripts = std::collections::BTreeSet::new();
        for (_, id, saved) in &entries {
            if is_selected(&selected, &input.name, id)? {
                active_scripts.insert(saved.destination.script.clone());
            }
        }
        let mut candidates = Vec::new();
        let mut pending = Vec::new();
        for (path, id, saved) in entries {
            if (canceled && input.abandon.as_ref() != Some(&id)) || saved.owner != self.owner {
                continue;
            }
            let is_active = is_selected(&selected, &input.name, &id)?;
            match classify_worker_cleanup_reservation(
                is_active,
                saved.retired,
                &saved.destination.script,
                &active_scripts,
            ) {
                WorkerCleanupDisposition::SkipSelected => continue,
                WorkerCleanupDisposition::RetireSupersededInPlace => {
                    // Delete only the superseded DO reservation row; the live Cloudflare Worker
                    // script is still served by the currently selected generation.
                    self.storage
                        .delete(&path)
                        .await
                        .map_err(|error| index_error(&error))?;
                    continue;
                }
                WorkerCleanupDisposition::Candidate => {
                    candidates.push(WorkerCleanupCandidate {
                        receipt: id,
                        destination: saved.destination,
                    });
                }
                WorkerCleanupDisposition::Pending => {
                    pending.push(WorkerCleanupCandidate {
                        receipt: id,
                        destination: saved.destination,
                    });
                }
            }
        }
        if !canceled {
            if let Some((history, call)) = recovery {
                history
                    .update_locked(&call.id, None, |record| {
                        record.record_cleanup_batch(timestamp_ms(&ctx.ctx), &candidates)
                    })
                    .await?;
            }
        }
        Ok(WorkerCleanupBatch {
            candidates,
            pending,
        })
    }

    async fn acknowledge(&self, ctx: RpcCtx, ack: WorkerCleanupAck) -> SandboxResult<Empty> {
        let _write = self.writes.lock().await;
        let recovery = self.history.as_ref().zip(HistoryCall::from_rpc(&ctx)?);
        let canceled = if let Some((history, call)) = &recovery {
            history
                .update_locked(&call.id, None, |record| {
                    let canceled =
                        record.authorize_cleanup(call, &ack.name, Some(&ack.receipt), true)?;
                    if canceled {
                        record.confirm_cancel_intent(&ack.receipt)?;
                    } else if !record.has_cleanup_receipt(&ack.receipt) {
                        return Err(SandboxError::Unauthorized.into());
                    }
                    Ok(canceled)
                })
                .await?
        } else {
            false
        };
        if self.selected(&ack.name, &ack.receipt).await? {
            return Err(SandboxError::Unauthorized.into());
        }
        if let Some(saved) = reservation(&self.storage, &ack.name, ack.receipt.as_str())
            .await
            .map_err(|error| index_error(&error))?
        {
            if saved.owner != self.owner || !saved.retired {
                return Err(SandboxError::Unauthorized.into());
            }
            self.storage
                .delete(&key(&ack.name, ack.receipt.as_str()))
                .await
                .map_err(|error| index_error(&error))?;
        }
        if let Some((history, call)) = recovery {
            let now = timestamp_ms(&ctx.ctx);
            history
                .update_locked(&call.id, None, |record| {
                    if canceled {
                        record.record(
                            now,
                            TaskStep::Cleanup,
                            TaskState::Canceled,
                            Some(TaskEvidence::Removed { id: ack.receipt }),
                            Some(TaskReason::Canceled),
                        )
                    } else {
                        record.record_cleaned_resource(now, ack.receipt);
                        Ok(())
                    }
                })
                .await?;
        }
        Ok(Empty {})
    }
}

impl SandboxService for CleanupService {
    async fn worker_cleanup_claim(
        &self,
        ctx: RpcCtx,
        request: Request<WorkerCleanupRequest>,
    ) -> ConnectResult<Response<WorkerCleanupBatch>> {
        SendWrapper::new(self.claim(ctx, request.into_message()))
            .await
            .map(Response::new)
            .map_err(|error| {
                error
                    .current_context()
                    .to_connect(self.limits.max_error_message)
                    .into()
            })
    }

    async fn worker_cleanup_ack(
        &self,
        ctx: RpcCtx,
        request: Request<WorkerCleanupAck>,
    ) -> ConnectResult<Response<Empty>> {
        SendWrapper::new(self.acknowledge(ctx, request.into_message()))
            .await
            .map(Response::new)
            .map_err(|error| {
                error
                    .current_context()
                    .to_connect(self.limits.max_error_message)
                    .into()
            })
    }
}

impl WorkerSandboxIndex {
    pub(crate) async fn reserve_worker(
        &self,
        candidate: &WorkerCandidate,
        owner: &WorkloadOwner,
        destination: WorkerPublicationDestination,
    ) -> SandboxResult<()> {
        self.mutate_worker(
            &candidate.receipt,
            Mutation::Reserve(Reservation {
                name: candidate.name.clone(),
                owner: owner.clone(),
                script_name: candidate.script_name.clone(),
                destination,
                retired: false,
            }),
        )
        .await
    }

    pub(crate) async fn retire_worker(
        &self,
        candidate: &WorkerCandidate,
        owner: &WorkloadOwner,
    ) -> SandboxResult<()> {
        self.mutate_worker(
            &candidate.receipt,
            Mutation::Retire {
                name: candidate.name.clone(),
                owner: Some(owner.clone()),
            },
        )
        .await
    }

    pub(crate) async fn retire_expired_worker(
        &self,
        candidate: &WorkerCandidate,
    ) -> SandboxResult<()> {
        self.mutate_worker(
            &candidate.receipt,
            Mutation::Retire {
                name: candidate.name.clone(),
                owner: None,
            },
        )
        .await
    }

    async fn mutate_worker(&self, id: &SandboxId, mutation: Mutation) -> SandboxResult<()> {
        let body = serde_json::to_vec(&mutation).map_err(|_| SandboxError::StreamLost)?;
        self.send(
            worker::Method::Post,
            format!("{MUTATION_PATH}{id}"),
            Some(body),
            None,
        )
        .await
    }
}
