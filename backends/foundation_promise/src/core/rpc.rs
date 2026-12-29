//! `ConnectRPC` service adapter exposing [`PromiseServer`] over Connect, `gRPC`, and `gRPC-Web`.

use crate::core::codec::{
    decode_audit_query, decode_cancel_promise_req, decode_create_promise_req,
    decode_create_task_req, decode_heartbeat_task_req, decode_lock_task_req,
    decode_register_worker_req, decode_settle_promise_req, decode_settle_task_req,
    decode_unlock_task_req, decode_update_document_req, encode_audit_page, encode_create_outcome,
    encode_promise, encode_worker_registration, parse_promise_id, server_error_to_rpc,
};
use crate::core::config::PromiseServerError;
use crate::core::server::PromiseServer;
use crate::proto::v1;
use crate::proto::v1::promise_service::{register_promise_service, PromiseService};
use buffa::MessageField;
use core::pin::Pin;
use foundation_connectrpc::{ConnectResult, Request, Response, Router, RpcCtx};
use foundation_core::durable::promises::shared::PromiseStore;
use futures::Stream;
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
        let (created, promise) = encode_create_outcome(&outcome).map_err(rpc_err)?;
        Ok(Response::new(v1::CreatePromiseResponse {
            created,
            promise: MessageField::some(promise),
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
        let (created, promise) = encode_create_outcome(&outcome).map_err(rpc_err)?;
        Ok(Response::new(v1::CreateTaskResponse {
            created,
            promise: MessageField::some(promise),
            ..Default::default()
        }))
    }

    async fn get_by_id(
        &self,
        _ctx: RpcCtx,
        request: Request<v1::GetByIdRequest>,
    ) -> ConnectResult<Response<v1::GetByIdResponse>> {
        let id = parse_promise_id(&request.msg.promise_id).map_err(rpc_err)?;
        let found = self.server.get_by_id(id).await.map_err(rpc_err)?;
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
        let found = self
            .server
            .get_by_name(&request.msg.unique_name)
            .await
            .map_err(rpc_err)?;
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
        let req = decode_lock_task_req(request.msg).map_err(rpc_err)?;
        let promise = self.server.lock_task(req).await.map_err(rpc_err)?;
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
        let req = decode_register_worker_req(request.msg).map_err(rpc_err)?;
        let reg = self
            .server
            .register_worker_with_endpoint(req, notify_endpoint)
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
        let caps: Vec<(String, String)> = request
            .msg
            .capabilities
            .into_iter()
            .map(|c| (c.action_name, c.version))
            .collect();
        let found = self
            .server
            .poll_pending_task(&caps)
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
}

/// Builds a [`Router`] with `PromiseService` registered against `server`.
#[must_use]
pub fn promise_router<S: PromiseStore + 'static>(server: Arc<PromiseServer<S>>) -> Router {
    let mut router = Router::new();
    register_promise_service(&mut router, Arc::new(PromiseRpcService::new(server)));
    router
}
