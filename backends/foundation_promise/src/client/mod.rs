//! Remote [`PromiseTransport`] implementation over any [`foundation_connectrpc::Transport`].

use crate::core::codec::{
    decode_audit_page, decode_create_outcome, decode_promise, decode_worker_registration,
    encode_audit_query, encode_cancel_promise_req, encode_create_promise_req,
    encode_create_task_req, encode_heartbeat_task_req, encode_lock_task_req,
    encode_register_worker_req_with_endpoint, encode_settle_promise_req, encode_settle_task_req,
    encode_unlock_task_req, encode_update_document_req, rpc_error_to_server, server_error_to_store,
};
use crate::core::config::{PromiseServerError, RegisterWorkerPayload, WorkerRegistration};
use crate::proto::v1;
use crate::proto::v1::promise_service::PromiseServiceClient;
use foundation_compact::SendWrapper;
use foundation_connectrpc::{ClientOptions, Request, RpcCtx, Transport};
use foundation_core::durable::promises::shared::{
    AuditEventPage, AuditEventQuery, CancelPromiseRequest, CreateOutcome, CreatePromiseRequest,
    CreateTaskRequest, LockTaskRequest, NameLimits, Promise, PromiseFuture, PromiseId,
    PromiseStoreError, PromiseTransport, ReleaseLockRequest, RenewLeaseRequest,
    SettlePromiseRequest, SettleTaskRequest, SignedRequest, UpdateDocumentRequest,
};
use std::sync::Arc;

/// Default base URL used for in-process or unconfigured [`RemotePromiseTransport`] instances.
pub const DEFAULT_REMOTE_BASE_URL: &str = "http://promise.local";

/// Configuration for [`RemotePromiseTransport`].
#[derive(Clone, Debug)]
pub struct RemotePromiseTransportConfig {
    /// Naming limits enforced locally before sending requests.
    pub name_limits: NameLimits,
    /// Base URL for `ConnectRPC` procedures (for example `"http://127.0.0.1:8080"`).
    pub base_url: String,
    /// `ConnectRPC` client options (protocol, codec, timeouts).
    pub client_options: ClientOptions,
}

impl Default for RemotePromiseTransportConfig {
    fn default() -> Self {
        Self {
            name_limits: NameLimits::default(),
            base_url: String::from(DEFAULT_REMOTE_BASE_URL),
            client_options: ClientOptions::new(),
        }
    }
}

impl RemotePromiseTransportConfig {
    /// Overrides the local [`NameLimits`].
    #[must_use]
    pub const fn with_name_limits(mut self, name_limits: NameLimits) -> Self {
        self.name_limits = name_limits;
        self
    }

    /// Overrides the `ConnectRPC` base URL.
    #[must_use]
    pub fn with_base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = base_url.into();
        self
    }

    /// Overrides the `ConnectRPC` [`ClientOptions`].
    #[must_use]
    pub fn with_client_options(mut self, client_options: ClientOptions) -> Self {
        self.client_options = client_options;
        self
    }
}

/// [`PromiseTransport`] backed by a `ConnectRPC` [`Transport`].
pub struct RemotePromiseTransport {
    client: Result<PromiseServiceClient, String>,
    config: RemotePromiseTransportConfig,
}

impl RemotePromiseTransport {
    /// Builds a new [`RemotePromiseTransport`] over `transport` with `config`.
    #[must_use]
    pub fn new(transport: Arc<dyn Transport>, config: RemotePromiseTransportConfig) -> Self {
        let client =
            PromiseServiceClient::new(transport, &config.base_url, config.client_options.clone())
                .map_err(|err| err.current_context().to_string());
        Self { client, config }
    }

    /// Builds a new [`RemotePromiseTransport`] using default configuration.
    #[must_use]
    pub fn with_default_config(transport: Arc<dyn Transport>) -> Self {
        Self::new(transport, RemotePromiseTransportConfig::default())
    }

    fn client(&self) -> Result<&PromiseServiceClient, PromiseServerError> {
        self.client.as_ref().map_err(|msg| {
            PromiseServerError::InvalidRequest(format!("invalid client config: {msg}"))
        })
    }

    fn client_for_store(&self) -> Result<&PromiseServiceClient, PromiseStoreError> {
        self.client().map_err(server_error_to_store)
    }

    /// Registers a signed worker and its capabilities on the remote server.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseServerError`] when the RPC call fails.
    pub async fn register_worker(
        &self,
        req: SignedRequest<RegisterWorkerPayload>,
    ) -> Result<WorkerRegistration, PromiseServerError> {
        self.register_worker_with_endpoint(req, None).await
    }

    /// Registers a signed worker with an optional server-push wakeup endpoint.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseServerError`] when the RPC call fails.
    pub async fn register_worker_with_endpoint(
        &self,
        req: SignedRequest<RegisterWorkerPayload>,
        notify_endpoint: Option<String>,
    ) -> Result<WorkerRegistration, PromiseServerError> {
        let client = self.client()?;
        let wire_req = encode_register_worker_req_with_endpoint(&req, notify_endpoint);
        let resp = client
            .register_worker(RpcCtx::background(), Request::new(wire_req))
            .await
            .map_err(|err| rpc_error_to_server(err.current_context()))?;
        let reg = resp.msg.registration.into_option().ok_or_else(|| {
            PromiseServerError::InvalidRequest(String::from(
                "register_worker response missing registration",
            ))
        })?;
        Ok(decode_worker_registration(reg))
    }

    /// Lists active non-expired worker registrations from the remote server.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseServerError`] when the RPC call fails.
    pub async fn list_worker_capabilities(
        &self,
    ) -> Result<Vec<WorkerRegistration>, PromiseServerError> {
        let client = self.client()?;
        let resp = client
            .list_worker_capabilities(
                RpcCtx::background(),
                Request::new(v1::ListWorkerCapabilitiesRequest::default()),
            )
            .await
            .map_err(|err| rpc_error_to_server(err.current_context()))?;
        Ok(resp
            .msg
            .workers
            .into_iter()
            .map(decode_worker_registration)
            .collect())
    }

    /// Watches a promise until it reaches a terminal state via `WatchPromise` server streaming.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseServerError`] when the RPC stream fails or closes without a terminal event.
    pub async fn watch_promise(&self, id: PromiseId) -> Result<Promise, PromiseServerError> {
        let client = self.client()?;
        let mut stream = client
            .watch_promise(
                RpcCtx::background(),
                Request::new(v1::WatchPromiseRequest {
                    promise_id: id.to_string(),
                    ..Default::default()
                }),
            )
            .await
            .map_err(|err| rpc_error_to_server(err.current_context()))?;

        match stream.receive().await {
            Ok(Some(event)) => {
                let wire = event.promise.into_option().ok_or_else(|| {
                    PromiseServerError::InvalidRequest(String::from(
                        "watch_promise event missing promise",
                    ))
                })?;
                decode_promise(wire)
            }
            Err(err) => Err(rpc_error_to_server(err.current_context())),
            Ok(None) => Err(PromiseServerError::Store(PromiseStoreError::Storage(
                String::from("watch_promise stream ended without terminal promise"),
            ))),
        }
    }
}

#[allow(clippy::needless_pass_by_value)]
fn map_rpc_store_err(
    err: foundation_errstacks::ErrorTrace<foundation_connectrpc::ConnectError>,
) -> PromiseStoreError {
    server_error_to_store(rpc_error_to_server(err.current_context()))
}

fn require_promise(field: Option<v1::Promise>, op: &str) -> Result<Promise, PromiseStoreError> {
    let wire = field
        .ok_or_else(|| PromiseStoreError::Storage(format!("{op} response missing promise")))?;
    decode_promise(wire).map_err(server_error_to_store)
}

impl PromiseTransport for RemotePromiseTransport {
    fn name_limits(&self) -> NameLimits {
        self.config.name_limits
    }

    fn create_promise(
        &self,
        req: SignedRequest<CreatePromiseRequest>,
    ) -> PromiseFuture<'_, CreateOutcome> {
        Box::pin(SendWrapper::new(async move {
            let client = self.client_for_store()?;
            let wire_req = encode_create_promise_req(&req).map_err(server_error_to_store)?;
            let resp = client
                .create_promise(RpcCtx::background(), Request::new(wire_req))
                .await
                .map_err(map_rpc_store_err)?;
            decode_create_outcome(resp.msg.created, resp.msg.promise.into_option())
                .map_err(server_error_to_store)
        }))
    }

    fn create_task(
        &self,
        req: SignedRequest<CreateTaskRequest>,
    ) -> PromiseFuture<'_, CreateOutcome> {
        Box::pin(SendWrapper::new(async move {
            let client = self.client_for_store()?;
            let wire_req = encode_create_task_req(&req).map_err(server_error_to_store)?;
            let resp = client
                .create_task(RpcCtx::background(), Request::new(wire_req))
                .await
                .map_err(map_rpc_store_err)?;
            decode_create_outcome(resp.msg.created, resp.msg.promise.into_option())
                .map_err(server_error_to_store)
        }))
    }

    fn get_by_name<'a>(&'a self, unique_name: &'a str) -> PromiseFuture<'a, Option<Promise>> {
        Box::pin(SendWrapper::new(async move {
            let client = self.client_for_store()?;
            let resp = client
                .get_by_name(
                    RpcCtx::background(),
                    Request::new(v1::GetByNameRequest {
                        unique_name: unique_name.to_owned(),
                        ..Default::default()
                    }),
                )
                .await
                .map_err(map_rpc_store_err)?;
            resp.msg
                .promise
                .into_option()
                .map(decode_promise)
                .transpose()
                .map_err(server_error_to_store)
        }))
    }

    fn get_by_id(&self, id: PromiseId) -> PromiseFuture<'_, Option<Promise>> {
        Box::pin(SendWrapper::new(async move {
            let client = self.client_for_store()?;
            let resp = client
                .get_by_id(
                    RpcCtx::background(),
                    Request::new(v1::GetByIdRequest {
                        promise_id: id.to_string(),
                        ..Default::default()
                    }),
                )
                .await
                .map_err(map_rpc_store_err)?;
            resp.msg
                .promise
                .into_option()
                .map(decode_promise)
                .transpose()
                .map_err(server_error_to_store)
        }))
    }

    fn lock_task(&self, req: SignedRequest<LockTaskRequest>) -> PromiseFuture<'_, Promise> {
        Box::pin(SendWrapper::new(async move {
            let client = self.client_for_store()?;
            let wire_req = encode_lock_task_req(&req);
            let resp = client
                .lock_task(RpcCtx::background(), Request::new(wire_req))
                .await
                .map_err(map_rpc_store_err)?;
            require_promise(resp.msg.promise.into_option(), "lock_task")
        }))
    }

    fn renew_lease(&self, req: SignedRequest<RenewLeaseRequest>) -> PromiseFuture<'_, Promise> {
        Box::pin(SendWrapper::new(async move {
            let client = self.client_for_store()?;
            let wire_req = encode_heartbeat_task_req(&req);
            let resp = client
                .heartbeat_task(RpcCtx::background(), Request::new(wire_req))
                .await
                .map_err(map_rpc_store_err)?;
            require_promise(resp.msg.promise.into_option(), "heartbeat_task")
        }))
    }

    fn release_lock(&self, req: SignedRequest<ReleaseLockRequest>) -> PromiseFuture<'_, Promise> {
        Box::pin(SendWrapper::new(async move {
            let client = self.client_for_store()?;
            let wire_req = encode_unlock_task_req(&req);
            let resp = client
                .unlock_task(RpcCtx::background(), Request::new(wire_req))
                .await
                .map_err(map_rpc_store_err)?;
            require_promise(resp.msg.promise.into_option(), "unlock_task")
        }))
    }

    fn expire_lease(&self, id: PromiseId) -> PromiseFuture<'_, Promise> {
        Box::pin(SendWrapper::new(async move {
            let client = self.client_for_store()?;
            let resp = client
                .expire_lease(
                    RpcCtx::background(),
                    Request::new(v1::ExpireLeaseRequest {
                        promise_id: id.to_string(),
                        ..Default::default()
                    }),
                )
                .await
                .map_err(map_rpc_store_err)?;
            require_promise(resp.msg.promise.into_option(), "expire_lease")
        }))
    }

    fn settle_promise(
        &self,
        req: SignedRequest<SettlePromiseRequest>,
    ) -> PromiseFuture<'_, Promise> {
        Box::pin(SendWrapper::new(async move {
            let client = self.client_for_store()?;
            let wire_req = encode_settle_promise_req(&req).map_err(server_error_to_store)?;
            let resp = client
                .settle_promise(RpcCtx::background(), Request::new(wire_req))
                .await
                .map_err(map_rpc_store_err)?;
            require_promise(resp.msg.promise.into_option(), "settle_promise")
        }))
    }

    fn settle_task(&self, req: SignedRequest<SettleTaskRequest>) -> PromiseFuture<'_, Promise> {
        Box::pin(SendWrapper::new(async move {
            let client = self.client_for_store()?;
            let wire_req = encode_settle_task_req(&req).map_err(server_error_to_store)?;
            let resp = client
                .settle_task(RpcCtx::background(), Request::new(wire_req))
                .await
                .map_err(map_rpc_store_err)?;
            require_promise(resp.msg.promise.into_option(), "settle_task")
        }))
    }

    fn cancel(&self, req: SignedRequest<CancelPromiseRequest>) -> PromiseFuture<'_, Promise> {
        Box::pin(SendWrapper::new(async move {
            let client = self.client_for_store()?;
            let wire_req = encode_cancel_promise_req(&req).map_err(server_error_to_store)?;
            let resp = client
                .cancel_promise(RpcCtx::background(), Request::new(wire_req))
                .await
                .map_err(map_rpc_store_err)?;
            require_promise(resp.msg.promise.into_option(), "cancel_promise")
        }))
    }

    fn expire_deadline(&self, id: PromiseId) -> PromiseFuture<'_, Promise> {
        Box::pin(SendWrapper::new(async move {
            let client = self.client_for_store()?;
            let resp = client
                .expire_deadline(
                    RpcCtx::background(),
                    Request::new(v1::ExpireDeadlineRequest {
                        promise_id: id.to_string(),
                        ..Default::default()
                    }),
                )
                .await
                .map_err(map_rpc_store_err)?;
            require_promise(resp.msg.promise.into_option(), "expire_deadline")
        }))
    }

    fn update_document(
        &self,
        req: SignedRequest<UpdateDocumentRequest>,
    ) -> PromiseFuture<'_, Promise> {
        Box::pin(SendWrapper::new(async move {
            let client = self.client_for_store()?;
            let wire_req = encode_update_document_req(&req);
            let resp = client
                .update_document(RpcCtx::background(), Request::new(wire_req))
                .await
                .map_err(map_rpc_store_err)?;
            require_promise(resp.msg.promise.into_option(), "update_document")
        }))
    }

    fn wait_settled(&self, id: PromiseId) -> PromiseFuture<'_, Promise> {
        Box::pin(SendWrapper::new(async move {
            self.watch_promise(id).await.map_err(server_error_to_store)
        }))
    }

    fn list_audit_events(&self, query: AuditEventQuery) -> PromiseFuture<'_, AuditEventPage> {
        Box::pin(SendWrapper::new(async move {
            let client = self.client_for_store()?;
            let resp = client
                .list_audit_events(
                    RpcCtx::background(),
                    Request::new(encode_audit_query(&query)),
                )
                .await
                .map_err(map_rpc_store_err)?;
            decode_audit_page(resp.msg).map_err(server_error_to_store)
        }))
    }

    fn poll_pending_task(
        &self,
        capabilities: &[(String, String)],
    ) -> PromiseFuture<'_, Option<Promise>> {
        let caps: Vec<v1::WorkerCapability> = capabilities
            .iter()
            .map(|(action_name, version)| v1::WorkerCapability {
                action_name: action_name.clone(),
                version: version.clone(),
                ..Default::default()
            })
            .collect();
        Box::pin(SendWrapper::new(async move {
            let client = self.client_for_store()?;
            let resp = client
                .poll_pending_task(
                    RpcCtx::background(),
                    Request::new(v1::PollPendingTaskRequest {
                        capabilities: caps,
                        ..Default::default()
                    }),
                )
                .await
                .map_err(map_rpc_store_err)?;
            resp.msg
                .promise
                .into_option()
                .map(decode_promise)
                .transpose()
                .map_err(server_error_to_store)
        }))
    }
}
