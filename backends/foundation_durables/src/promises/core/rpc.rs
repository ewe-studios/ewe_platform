//! `ConnectRPC` service adapter exposing [`PromiseServer`] over Connect, `gRPC`, and `gRPC-Web`.

use crate::promises::core::codec::{
    decode_audit_query, decode_cancel_promise_req, decode_clear_quarantine_req,
    decode_create_promise_req, decode_create_schedule_req, decode_create_task_req,
    decode_dead_letter_query, decode_decide_approval_req, decode_delete_schedule_req,
    decode_heartbeat_task_req, decode_lock_task_req, decode_operational_metrics_query,
    decode_pause_schedule_req, decode_quarantine_list_query, decode_register_worker_req,
    decode_resume_schedule_req, decode_schedule_list_query, decode_settle_promise_req,
    decode_settle_task_req, decode_trigger_promise_req, decode_unlock_task_req,
    decode_update_document_req, encode_ancestry_snapshot, encode_approval_request,
    encode_audit_page, encode_create_outcome, encode_create_schedule_outcome,
    encode_dead_letter_page, encode_operational_metrics, encode_promise, encode_quarantine_page,
    encode_quarantine_record, encode_schedule, encode_schedule_page, encode_tick_schedules_report,
    encode_trigger_outcome, encode_worker_registration, parse_promise_id, parse_schedule_id,
    server_error_to_rpc,
};
use crate::promises::core::config::PromiseServerError;
use crate::promises::core::server::PromiseServer;
use crate::promises::proto::v1;
use crate::promises::proto::v1::promise_service::{register_promise_service, PromiseService};
use buffa::MessageField;
use core::pin::Pin;
use foundation_auth::{AuthPrincipal, PrincipalKind};
use foundation_connectrpc::{ConnectResult, Request, Response, Router, RpcCtx};
use foundation_core::durable::promises::shared::PromiseStore;
use futures::Stream;
use std::str::FromStr;
use std::sync::Arc;

/// `ConnectRPC` service wrapper around an authoritative [`PromiseServer`].
pub struct PromiseRpcService<S: PromiseStore + 'static> {
    server: Arc<PromiseServer<S>>,
}

impl<S: PromiseStore + 'static> PromiseRpcService<S> {
    /// Creates a new [`PromiseRpcService`] delegating to `server`.
    #[must_use]
    pub const fn new(server: Arc<PromiseServer<S>>) -> Self {
        Self { server }
    }

    /// Returns a shared reference to the underlying [`PromiseServer`].
    #[must_use]
    pub const fn server(&self) -> &Arc<PromiseServer<S>> {
        &self.server
    }
}

fn rpc_err(
    err: PromiseServerError,
) -> foundation_errstacks::ErrorTrace<foundation_connectrpc::ConnectError> {
    server_error_to_rpc(err).into()
}

impl<S: PromiseStore + 'static> PromiseService for PromiseRpcService<S> {
    async fn create_promise(
        &self,
        _ctx: RpcCtx,
        request: Request<v1::CreatePromiseRequest>,
    ) -> ConnectResult<Response<v1::CreatePromiseResponse>> {
        let req = decode_create_promise_req(request.msg).map_err(rpc_err)?;
        let outcome = self.server.create_promise(req).await.map_err(rpc_err)?;
        let (created, promise, ancestry) = encode_create_outcome(&outcome).map_err(rpc_err)?;
        Ok(Response::new(v1::CreatePromiseResponse {
            created,
            promise: MessageField::some(promise),
            ancestry: ancestry.map_or_else(MessageField::none, MessageField::some),
            ..Default::default()
        }))
    }

    async fn create_task(
        &self,
        _ctx: RpcCtx,
        request: Request<v1::CreateTaskRequest>,
    ) -> ConnectResult<Response<v1::CreateTaskResponse>> {
        let req = decode_create_task_req(request.msg).map_err(rpc_err)?;
        let outcome = self.server.create_task(req).await.map_err(rpc_err)?;
        let (created, promise, ancestry) = encode_create_outcome(&outcome).map_err(rpc_err)?;
        Ok(Response::new(v1::CreateTaskResponse {
            created,
            promise: MessageField::some(promise),
            ancestry: ancestry.map_or_else(MessageField::none, MessageField::some),
            ..Default::default()
        }))
    }

    async fn get_by_id(
        &self,
        _ctx: RpcCtx,
        request: Request<v1::GetByIdRequest>,
    ) -> ConnectResult<Response<v1::GetByIdResponse>> {
        let id = parse_promise_id(&request.msg.promise_id).map_err(rpc_err)?;
        let found = match request.msg.worker_scope.as_deref() {
            Some("") => self
                .server
                .get_by_id_scoped(id, None)
                .await
                .map_err(rpc_err)?,
            Some(scope) => self
                .server
                .get_by_id_scoped(id, Some(scope))
                .await
                .map_err(rpc_err)?,
            None => self.server.get_by_id(id).await.map_err(rpc_err)?,
        };
        let promise = found
            .as_ref()
            .map(encode_promise)
            .transpose()
            .map_err(rpc_err)?
            .map_or_else(MessageField::none, MessageField::some);
        Ok(Response::new(v1::GetByIdResponse {
            promise,
            ..Default::default()
        }))
    }

    async fn get_by_name(
        &self,
        _ctx: RpcCtx,
        request: Request<v1::GetByNameRequest>,
    ) -> ConnectResult<Response<v1::GetByNameResponse>> {
        let found = match request.msg.worker_scope.as_deref() {
            Some("") => self
                .server
                .get_by_name_scoped(&request.msg.unique_name, None)
                .await
                .map_err(rpc_err)?,
            Some(scope) => self
                .server
                .get_by_name_scoped(&request.msg.unique_name, Some(scope))
                .await
                .map_err(rpc_err)?,
            None => self
                .server
                .get_by_name(&request.msg.unique_name)
                .await
                .map_err(rpc_err)?,
        };
        let promise = found
            .as_ref()
            .map(encode_promise)
            .transpose()
            .map_err(rpc_err)?
            .map_or_else(MessageField::none, MessageField::some);
        Ok(Response::new(v1::GetByNameResponse {
            promise,
            ..Default::default()
        }))
    }

    async fn lock_task(
        &self,
        _ctx: RpcCtx,
        request: Request<v1::LockTaskRequest>,
    ) -> ConnectResult<Response<v1::LockTaskResponse>> {
        let worker_scope = request.msg.worker_scope.clone();
        let req = decode_lock_task_req(request.msg).map_err(rpc_err)?;
        let promise = match worker_scope.as_deref() {
            Some("") => self
                .server
                .lock_task_scoped(req, None)
                .await
                .map_err(rpc_err)?,
            Some(scope) => self
                .server
                .lock_task_scoped(req, Some(scope))
                .await
                .map_err(rpc_err)?,
            None => self.server.lock_task(req).await.map_err(rpc_err)?,
        };
        let encoded = encode_promise(&promise).map_err(rpc_err)?;
        Ok(Response::new(v1::LockTaskResponse {
            promise: MessageField::some(encoded),
            ..Default::default()
        }))
    }

    async fn heartbeat_task(
        &self,
        _ctx: RpcCtx,
        request: Request<v1::HeartbeatTaskRequest>,
    ) -> ConnectResult<Response<v1::HeartbeatTaskResponse>> {
        let req = decode_heartbeat_task_req(request.msg).map_err(rpc_err)?;
        let promise = self.server.renew_lease(req).await.map_err(rpc_err)?;
        let encoded = encode_promise(&promise).map_err(rpc_err)?;
        Ok(Response::new(v1::HeartbeatTaskResponse {
            promise: MessageField::some(encoded),
            ..Default::default()
        }))
    }

    async fn unlock_task(
        &self,
        _ctx: RpcCtx,
        request: Request<v1::UnlockTaskRequest>,
    ) -> ConnectResult<Response<v1::UnlockTaskResponse>> {
        let req = decode_unlock_task_req(request.msg).map_err(rpc_err)?;
        let promise = self.server.release_lock(req).await.map_err(rpc_err)?;
        let encoded = encode_promise(&promise).map_err(rpc_err)?;
        Ok(Response::new(v1::UnlockTaskResponse {
            promise: MessageField::some(encoded),
            ..Default::default()
        }))
    }

    async fn expire_lease(
        &self,
        _ctx: RpcCtx,
        request: Request<v1::ExpireLeaseRequest>,
    ) -> ConnectResult<Response<v1::ExpireLeaseResponse>> {
        let id = parse_promise_id(&request.msg.promise_id).map_err(rpc_err)?;
        let promise = self.server.expire_lease(id).await.map_err(rpc_err)?;
        let encoded = encode_promise(&promise).map_err(rpc_err)?;
        Ok(Response::new(v1::ExpireLeaseResponse {
            promise: MessageField::some(encoded),
            ..Default::default()
        }))
    }

    async fn settle_promise(
        &self,
        _ctx: RpcCtx,
        request: Request<v1::SettlePromiseRequest>,
    ) -> ConnectResult<Response<v1::SettlePromiseResponse>> {
        let req = decode_settle_promise_req(request.msg).map_err(rpc_err)?;
        let promise = self.server.settle_promise(req).await.map_err(rpc_err)?;
        let encoded = encode_promise(&promise).map_err(rpc_err)?;
        Ok(Response::new(v1::SettlePromiseResponse {
            promise: MessageField::some(encoded),
            ..Default::default()
        }))
    }

    async fn settle_task(
        &self,
        _ctx: RpcCtx,
        request: Request<v1::SettleTaskRequest>,
    ) -> ConnectResult<Response<v1::SettleTaskResponse>> {
        let req = decode_settle_task_req(request.msg).map_err(rpc_err)?;
        let promise = self.server.settle_task(req).await.map_err(rpc_err)?;
        let encoded = encode_promise(&promise).map_err(rpc_err)?;
        Ok(Response::new(v1::SettleTaskResponse {
            promise: MessageField::some(encoded),
            ..Default::default()
        }))
    }

    async fn cancel_promise(
        &self,
        _ctx: RpcCtx,
        request: Request<v1::CancelPromiseRequest>,
    ) -> ConnectResult<Response<v1::CancelPromiseResponse>> {
        let req = decode_cancel_promise_req(request.msg).map_err(rpc_err)?;
        let promise = self.server.cancel(req).await.map_err(rpc_err)?;
        let encoded = encode_promise(&promise).map_err(rpc_err)?;
        Ok(Response::new(v1::CancelPromiseResponse {
            promise: MessageField::some(encoded),
            ..Default::default()
        }))
    }

    async fn expire_deadline(
        &self,
        _ctx: RpcCtx,
        request: Request<v1::ExpireDeadlineRequest>,
    ) -> ConnectResult<Response<v1::ExpireDeadlineResponse>> {
        let id = parse_promise_id(&request.msg.promise_id).map_err(rpc_err)?;
        let promise = self.server.expire_deadline(id).await.map_err(rpc_err)?;
        let encoded = encode_promise(&promise).map_err(rpc_err)?;
        Ok(Response::new(v1::ExpireDeadlineResponse {
            promise: MessageField::some(encoded),
            ..Default::default()
        }))
    }

    async fn update_document(
        &self,
        _ctx: RpcCtx,
        request: Request<v1::UpdateDocumentRequest>,
    ) -> ConnectResult<Response<v1::UpdateDocumentResponse>> {
        let req = decode_update_document_req(request.msg).map_err(rpc_err)?;
        let promise = self.server.update_document(req).await.map_err(rpc_err)?;
        let encoded = encode_promise(&promise).map_err(rpc_err)?;
        Ok(Response::new(v1::UpdateDocumentResponse {
            promise: MessageField::some(encoded),
            ..Default::default()
        }))
    }

    async fn list_audit_events(
        &self,
        _ctx: RpcCtx,
        request: Request<v1::ListAuditEventsRequest>,
    ) -> ConnectResult<Response<v1::ListAuditEventsResponse>> {
        let query = decode_audit_query(request.msg).map_err(rpc_err)?;
        let page = self
            .server
            .list_audit_events(query)
            .await
            .map_err(rpc_err)?;
        let resp = encode_audit_page(&page).map_err(rpc_err)?;
        Ok(Response::new(resp))
    }

    async fn register_worker(
        &self,
        _ctx: RpcCtx,
        request: Request<v1::RegisterWorkerRequest>,
    ) -> ConnectResult<Response<v1::RegisterWorkerResponse>> {
        let notify_endpoint = request.msg.notify_endpoint.clone();
        let scope = request.msg.scope.clone();
        let req = decode_register_worker_req(request.msg).map_err(rpc_err)?;
        let reg = self
            .server
            .register_worker_with_endpoint_and_scope(req, notify_endpoint, scope)
            .await
            .map_err(rpc_err)?;
        Ok(Response::new(v1::RegisterWorkerResponse {
            registration: MessageField::some(encode_worker_registration(&reg)),
            ..Default::default()
        }))
    }

    async fn list_worker_capabilities(
        &self,
        _ctx: RpcCtx,
        _request: Request<v1::ListWorkerCapabilitiesRequest>,
    ) -> ConnectResult<Response<v1::ListWorkerCapabilitiesResponse>> {
        let workers = self
            .server
            .list_worker_capabilities()
            .await
            .map_err(rpc_err)?;
        Ok(Response::new(v1::ListWorkerCapabilitiesResponse {
            workers: workers.iter().map(encode_worker_registration).collect(),
            ..Default::default()
        }))
    }

    async fn poll_pending_task(
        &self,
        _ctx: RpcCtx,
        request: Request<v1::PollPendingTaskRequest>,
    ) -> ConnectResult<Response<v1::PollPendingTaskResponse>> {
        let worker_scope = request.msg.worker_scope;
        let caps: Vec<(String, String)> = request
            .msg
            .capabilities
            .into_iter()
            .map(|c| (c.action_name, c.version))
            .collect();
        let found = self
            .server
            .poll_pending_task_scoped(&caps, worker_scope.as_deref())
            .await
            .map_err(rpc_err)?;
        let promise = found
            .as_ref()
            .map(encode_promise)
            .transpose()
            .map_err(rpc_err)?
            .map_or_else(MessageField::none, MessageField::some);
        Ok(Response::new(v1::PollPendingTaskResponse {
            promise,
            ..Default::default()
        }))
    }

    #[allow(clippy::unused_async_trait_impl)]
    async fn watch_promise(
        &self,
        _ctx: RpcCtx,
        request: Request<v1::WatchPromiseRequest>,
    ) -> ConnectResult<Pin<Box<dyn Stream<Item = ConnectResult<v1::WatchPromiseEvent>> + Send>>>
    {
        let id = parse_promise_id(&request.msg.promise_id).map_err(rpc_err)?;
        let server = Arc::clone(&self.server);
        let stream = futures::stream::once(async move {
            let promise = server.watch_promise(id).await.map_err(rpc_err)?;
            let encoded = encode_promise(&promise).map_err(rpc_err)?;
            Ok(v1::WatchPromiseEvent {
                promise: MessageField::some(encoded),
                ..Default::default()
            })
        });
        Ok(Box::pin(stream))
    }

    async fn create_schedule(
        &self,
        _ctx: RpcCtx,
        request: Request<v1::CreateScheduleRequest>,
    ) -> ConnectResult<Response<v1::CreateScheduleResponse>> {
        let req = decode_create_schedule_req(request.msg).map_err(rpc_err)?;
        let outcome = self.server.create_schedule(req).await.map_err(rpc_err)?;
        let (created, schedule) = encode_create_schedule_outcome(&outcome).map_err(rpc_err)?;
        Ok(Response::new(v1::CreateScheduleResponse {
            created,
            schedule: MessageField::some(schedule),
            ..Default::default()
        }))
    }

    async fn get_schedule_by_id(
        &self,
        _ctx: RpcCtx,
        request: Request<v1::GetScheduleByIdRequest>,
    ) -> ConnectResult<Response<v1::GetScheduleResponse>> {
        let id = parse_schedule_id(&request.msg.schedule_id).map_err(rpc_err)?;
        let found = self.server.get_schedule_by_id(id).await.map_err(rpc_err)?;
        let schedule = found
            .as_ref()
            .map(encode_schedule)
            .transpose()
            .map_err(rpc_err)?
            .map_or_else(MessageField::none, MessageField::some);
        Ok(Response::new(v1::GetScheduleResponse {
            schedule,
            ..Default::default()
        }))
    }

    async fn get_schedule_by_name(
        &self,
        _ctx: RpcCtx,
        request: Request<v1::GetScheduleByNameRequest>,
    ) -> ConnectResult<Response<v1::GetScheduleResponse>> {
        let found = self
            .server
            .get_schedule_by_name(&request.msg.unique_name)
            .await
            .map_err(rpc_err)?;
        let schedule = found
            .as_ref()
            .map(encode_schedule)
            .transpose()
            .map_err(rpc_err)?
            .map_or_else(MessageField::none, MessageField::some);
        Ok(Response::new(v1::GetScheduleResponse {
            schedule,
            ..Default::default()
        }))
    }

    async fn pause_schedule(
        &self,
        _ctx: RpcCtx,
        request: Request<v1::PauseScheduleRequest>,
    ) -> ConnectResult<Response<v1::ScheduleResponse>> {
        let req = decode_pause_schedule_req(request.msg).map_err(rpc_err)?;
        let schedule = self.server.pause_schedule(req).await.map_err(rpc_err)?;
        let encoded = encode_schedule(&schedule).map_err(rpc_err)?;
        Ok(Response::new(v1::ScheduleResponse {
            schedule: MessageField::some(encoded),
            ..Default::default()
        }))
    }

    async fn resume_schedule(
        &self,
        _ctx: RpcCtx,
        request: Request<v1::ResumeScheduleRequest>,
    ) -> ConnectResult<Response<v1::ScheduleResponse>> {
        let req = decode_resume_schedule_req(request.msg).map_err(rpc_err)?;
        let schedule = self.server.resume_schedule(req).await.map_err(rpc_err)?;
        let encoded = encode_schedule(&schedule).map_err(rpc_err)?;
        Ok(Response::new(v1::ScheduleResponse {
            schedule: MessageField::some(encoded),
            ..Default::default()
        }))
    }

    async fn delete_schedule(
        &self,
        _ctx: RpcCtx,
        request: Request<v1::DeleteScheduleRequest>,
    ) -> ConnectResult<Response<v1::ScheduleResponse>> {
        let req = decode_delete_schedule_req(request.msg).map_err(rpc_err)?;
        let schedule = self.server.delete_schedule(req).await.map_err(rpc_err)?;
        let encoded = encode_schedule(&schedule).map_err(rpc_err)?;
        Ok(Response::new(v1::ScheduleResponse {
            schedule: MessageField::some(encoded),
            ..Default::default()
        }))
    }

    async fn list_schedules(
        &self,
        _ctx: RpcCtx,
        request: Request<v1::ListSchedulesRequest>,
    ) -> ConnectResult<Response<v1::ListSchedulesResponse>> {
        let query = decode_schedule_list_query(request.msg).map_err(rpc_err)?;
        let page = self.server.list_schedules(query).await.map_err(rpc_err)?;
        let resp = encode_schedule_page(&page).map_err(rpc_err)?;
        Ok(Response::new(resp))
    }

    async fn tick_schedules(
        &self,
        _ctx: RpcCtx,
        _request: Request<v1::TickSchedulesRequest>,
    ) -> ConnectResult<Response<v1::TickSchedulesResponse>> {
        let report = self.server.tick_schedules().await.map_err(rpc_err)?;
        Ok(Response::new(encode_tick_schedules_report(&report)))
    }

    async fn get_quarantine(
        &self,
        _ctx: RpcCtx,
        request: Request<v1::GetQuarantineRequest>,
    ) -> ConnectResult<Response<v1::GetQuarantineResponse>> {
        let found = self
            .server
            .get_quarantine(
                &request.msg.action_name,
                &request.msg.version,
                &request.msg.scope_key,
            )
            .await
            .map_err(rpc_err)?;
        let record = found
            .as_ref()
            .map(encode_quarantine_record)
            .map_or_else(MessageField::none, MessageField::some);
        Ok(Response::new(v1::GetQuarantineResponse {
            record,
            ..Default::default()
        }))
    }

    async fn list_quarantines(
        &self,
        _ctx: RpcCtx,
        request: Request<v1::ListQuarantinesRequest>,
    ) -> ConnectResult<Response<v1::ListQuarantinesResponse>> {
        let query = decode_quarantine_list_query(request.msg).map_err(rpc_err)?;
        let page = self.server.list_quarantines(query).await.map_err(rpc_err)?;
        Ok(Response::new(encode_quarantine_page(&page)))
    }

    async fn clear_quarantine(
        &self,
        _ctx: RpcCtx,
        request: Request<v1::ClearQuarantineRequest>,
    ) -> ConnectResult<Response<v1::ClearQuarantineResponse>> {
        let req = decode_clear_quarantine_req(request.msg).map_err(rpc_err)?;
        let cleared = self.server.clear_quarantine(req).await.map_err(rpc_err)?;
        let record = cleared
            .as_ref()
            .map(encode_quarantine_record)
            .map_or_else(MessageField::none, MessageField::some);
        Ok(Response::new(v1::ClearQuarantineResponse {
            record,
            ..Default::default()
        }))
    }

    async fn get_ancestry_latest(
        &self,
        _ctx: RpcCtx,
        request: Request<v1::GetAncestryLatestRequest>,
    ) -> ConnectResult<Response<v1::GetAncestryLatestResponse>> {
        let exclude_promise_id = request
            .msg
            .exclude_promise_id
            .as_deref()
            .map(parse_promise_id)
            .transpose()
            .map_err(rpc_err)?;
        let snapshot = self
            .server
            .get_ancestry_latest(&request.msg.ancestry_group_id, exclude_promise_id)
            .await
            .map_err(rpc_err)?;
        let encoded = encode_ancestry_snapshot(&snapshot).map_err(rpc_err)?;
        Ok(Response::new(v1::GetAncestryLatestResponse {
            snapshot: MessageField::some(encoded),
            ..Default::default()
        }))
    }

    async fn trigger_promise(
        &self,
        _ctx: RpcCtx,
        request: Request<v1::TriggerPromiseRequest>,
    ) -> ConnectResult<Response<v1::TriggerPromiseResponse>> {
        let req = decode_trigger_promise_req(request.msg).map_err(rpc_err)?;
        let outcome = self.server.trigger_promise(req).await.map_err(rpc_err)?;
        let (triggered, promise) = encode_trigger_outcome(&outcome).map_err(rpc_err)?;
        Ok(Response::new(v1::TriggerPromiseResponse {
            triggered,
            promise: MessageField::some(promise),
            ..Default::default()
        }))
    }

    async fn get_operational_metrics(
        &self,
        _ctx: RpcCtx,
        request: Request<v1::GetOperationalMetricsRequest>,
    ) -> ConnectResult<Response<v1::GetOperationalMetricsResponse>> {
        let query = decode_operational_metrics_query(request.msg).map_err(rpc_err)?;
        let metrics = self
            .server
            .get_operational_metrics(query)
            .await
            .map_err(rpc_err)?;
        Ok(Response::new(v1::GetOperationalMetricsResponse {
            metrics: MessageField::some(encode_operational_metrics(&metrics)),
            ..Default::default()
        }))
    }

    async fn list_dead_letters(
        &self,
        _ctx: RpcCtx,
        request: Request<v1::ListDeadLettersRequest>,
    ) -> ConnectResult<Response<v1::ListDeadLettersResponse>> {
        let query = decode_dead_letter_query(request.msg).map_err(rpc_err)?;
        let page = self
            .server
            .list_dead_letters(query)
            .await
            .map_err(rpc_err)?;
        let resp = encode_dead_letter_page(&page).map_err(rpc_err)?;
        Ok(Response::new(resp))
    }

    async fn get_approval_request(
        &self,
        _ctx: RpcCtx,
        request: Request<v1::GetApprovalRequest>,
    ) -> ConnectResult<Response<v1::GetApprovalResponse>> {
        let kind = match request.msg.caller_kind.as_deref() {
            Some(raw) if !raw.is_empty() => PrincipalKind::from_str(raw)
                .map_err(|err| rpc_err(PromiseServerError::InvalidRequest(err)))?,
            _ => PrincipalKind::Human,
        };
        let subject = request
            .msg
            .caller_subject
            .unwrap_or_else(|| String::from("rpc-caller"));
        let caller = AuthPrincipal::new(kind, subject);
        let approval = self
            .server
            .get_approval(&caller, &request.msg.approval_id)
            .await
            .map_err(rpc_err)?;
        Ok(Response::new(v1::GetApprovalResponse {
            approval: MessageField::some(encode_approval_request(&approval)),
            ..Default::default()
        }))
    }

    async fn decide_approval(
        &self,
        _ctx: RpcCtx,
        request: Request<v1::DecideApprovalRequest>,
    ) -> ConnectResult<Response<v1::DecideApprovalResponse>> {
        let (approval_id, caller, decision) =
            decode_decide_approval_req(request.msg).map_err(rpc_err)?;
        let approval = self
            .server
            .decide_approval(&caller, &approval_id, decision)
            .await
            .map_err(rpc_err)?;
        Ok(Response::new(v1::DecideApprovalResponse {
            approval: MessageField::some(encode_approval_request(&approval)),
            ..Default::default()
        }))
    }
}

/// Builds a [`Router`] with `PromiseService` registered against `server`.
#[must_use]
pub fn promise_router<S: PromiseStore + 'static>(server: Arc<PromiseServer<S>>) -> Router {
    let mut router = Router::new();
    register_promise_service(&mut router, Arc::new(PromiseRpcService::new(server)));
    router
}
