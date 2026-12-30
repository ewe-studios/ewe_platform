//! Remote [`PromiseTransport`] implementation over any [`foundation_connectrpc::Transport`].

use crate::promises::core::codec::{
    decode_ancestry_snapshot, decode_approval_request, decode_audit_page, decode_create_outcome,
    decode_create_schedule_outcome, decode_dead_letter_page, decode_operational_metrics,
    decode_promise, decode_quarantine_page, decode_quarantine_record, decode_schedule,
    decode_schedule_page, decode_tick_schedules_report, decode_trigger_outcome,
    decode_worker_registration, encode_audit_query, encode_cancel_promise_req,
    encode_clear_quarantine_req, encode_create_promise_req, encode_create_schedule_req,
    encode_create_task_req, encode_dead_letter_query, encode_decide_approval_req,
    encode_delete_schedule_req, encode_heartbeat_task_req, encode_lock_task_req,
    encode_lock_task_req_scoped, encode_operational_metrics_query, encode_pause_schedule_req,
    encode_quarantine_list_query, encode_register_worker_req_with_endpoint,
    encode_resume_schedule_req, encode_schedule_list_query, encode_settle_promise_req,
    encode_settle_task_req, encode_trigger_promise_req, encode_unlock_task_req,
    encode_update_document_req, rpc_error_to_server, server_error_to_store,
};
use crate::promises::core::config::{
    PromiseServerError, RegisterWorkerPayload, WorkerRegistration,
};
use crate::promises::proto::v1;
use crate::promises::proto::v1::promise_service::PromiseServiceClient;
#[cfg(not(target_family = "wasm"))]
use core::time::Duration;
use foundation_auth::{AuthPrincipal, PrincipalKind};
#[cfg(not(target_family = "wasm"))]
use foundation_compact::crypto::ActorSigner;
use foundation_compact::SendWrapper;
#[cfg(not(target_family = "wasm"))]
use foundation_connectrpc::H1Transport;
#[cfg(all(feature = "multi", not(target_family = "wasm")))]
use foundation_connectrpc::H2Transport;
use foundation_connectrpc::{ClientOptions, Request, RpcCtx, Transport};
#[cfg(not(target_family = "wasm"))]
use foundation_context::Ctx;
use foundation_core::durable::promises::shared::{
    AncestrySnapshot, AuditEventPage, AuditEventQuery, CancelPromiseRequest,
    ClearQuarantineRequest, CreateOutcome, CreatePromiseRequest, CreateScheduleOutcome,
    CreateScheduleRequest, CreateTaskRequest, DeadLetterPage, DeadLetterQuery,
    DeleteScheduleRequest, LockTaskRequest, NameLimits, OperationalMetrics,
    OperationalMetricsQuery, PauseScheduleRequest, Promise, PromiseFuture, PromiseId,
    PromiseStoreError, PromiseTransport, QuarantineListQuery, QuarantinePage, QuarantineRecord,
    ReleaseLockRequest, RenewLeaseRequest, ResumeScheduleRequest, Schedule, ScheduleId,
    ScheduleListQuery, SchedulePage, SettlePromiseRequest, SettleTaskRequest, SignedRequest,
    TickSchedulesReport, TriggerOutcome, TriggerPromiseRequest, UpdateDocumentRequest,
};
#[cfg(not(target_family = "wasm"))]
use foundation_core::durable::promises::shared::{ClientConfig, DurableTaskClient};
#[cfg(not(target_family = "wasm"))]
use foundation_netio::HttpClientBuilder;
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

/// Protocol selection for [`PromiseClientBuilder`].
#[cfg(not(target_family = "wasm"))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PromiseClientProtocol {
    /// `ConnectRPC` over HTTP/1.1 (`H1Transport`).
    #[default]
    Http1,
    /// `ConnectRPC` over HTTP/2 (`H2Transport`).
    #[cfg(all(feature = "multi", not(target_family = "wasm")))]
    Http2,
}

/// Fluent builder for a remote [`DurableTaskClient`].
#[cfg(not(target_family = "wasm"))]
pub struct PromiseClientBuilder {
    base_url: String,
    signer: Arc<dyn ActorSigner>,
    protocol: PromiseClientProtocol,
    read_timeout: Option<Duration>,
    client_config: ClientConfig,
    ctx: Option<Ctx>,
}

#[cfg(not(target_family = "wasm"))]
impl PromiseClientBuilder {
    /// Creates a builder targeting `base_url` with `signer`.
    #[must_use]
    pub fn new(base_url: impl Into<String>, signer: impl ActorSigner + 'static) -> Self {
        Self {
            base_url: base_url.into(),
            signer: Arc::new(signer),
            protocol: PromiseClientProtocol::default(),
            read_timeout: None,
            client_config: ClientConfig::default(),
            ctx: None,
        }
    }

    /// Sets the `ConnectRPC` transport protocol.
    #[must_use]
    pub const fn with_protocol(mut self, protocol: PromiseClientProtocol) -> Self {
        self.protocol = protocol;
        self
    }

    /// Sets the HTTP/1.1 read timeout.
    #[must_use]
    pub const fn with_read_timeout(mut self, timeout: Duration) -> Self {
        self.read_timeout = Some(timeout);
        self
    }

    /// Overrides the [`ClientConfig`] passed to [`DurableTaskClient`].
    #[must_use]
    pub const fn with_client_config(mut self, config: ClientConfig) -> Self {
        self.client_config = config;
        self
    }

    /// Overrides the runtime [`Ctx`] passed to [`DurableTaskClient`].
    #[must_use]
    pub fn with_ctx(mut self, ctx: Ctx) -> Self {
        self.ctx = Some(ctx);
        self
    }

    /// Builds the configured [`DurableTaskClient`] over [`RemotePromiseTransport`].
    #[must_use]
    pub fn build(self) -> DurableTaskClient<RemotePromiseTransport> {
        let transport: Arc<dyn Transport> = match self.protocol {
            PromiseClientProtocol::Http1 => {
                let mut builder = HttpClientBuilder::new();
                if let Some(timeout) = self.read_timeout {
                    builder = builder.read_timeout(timeout);
                }
                Arc::new(H1Transport::new(builder.build()))
            }
            #[cfg(all(feature = "multi", not(target_family = "wasm")))]
            PromiseClientProtocol::Http2 => Arc::new(H2Transport::new()),
        };
        let config = RemotePromiseTransportConfig::default()
            .with_base_url(self.base_url.trim_end_matches('/'));
        let remote = Arc::new(RemotePromiseTransport::new(transport, config));
        let ctx = self.ctx.unwrap_or_else(foundation_core::env::host);
        DurableTaskClient::new(remote, self.signer, ctx, self.client_config)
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

fn require_schedule(field: Option<v1::Schedule>, op: &str) -> Result<Schedule, PromiseStoreError> {
    let wire = field
        .ok_or_else(|| PromiseStoreError::Storage(format!("{op} response missing schedule")))?;
    decode_schedule(wire).map_err(server_error_to_store)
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
            decode_create_outcome(
                resp.msg.created,
                resp.msg.promise.into_option(),
                resp.msg.ancestry.into_option(),
            )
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
            decode_create_outcome(
                resp.msg.created,
                resp.msg.promise.into_option(),
                resp.msg.ancestry.into_option(),
            )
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

    fn create_schedule(
        &self,
        req: SignedRequest<CreateScheduleRequest>,
    ) -> PromiseFuture<'_, CreateScheduleOutcome> {
        Box::pin(SendWrapper::new(async move {
            let client = self.client_for_store()?;
            let wire_req = encode_create_schedule_req(&req).map_err(server_error_to_store)?;
            let resp = client
                .create_schedule(RpcCtx::background(), Request::new(wire_req))
                .await
                .map_err(map_rpc_store_err)?;
            decode_create_schedule_outcome(resp.msg.created, resp.msg.schedule.into_option())
                .map_err(server_error_to_store)
        }))
    }

    fn get_schedule_by_id(&self, id: ScheduleId) -> PromiseFuture<'_, Option<Schedule>> {
        Box::pin(SendWrapper::new(async move {
            let client = self.client_for_store()?;
            let resp = client
                .get_schedule_by_id(
                    RpcCtx::background(),
                    Request::new(v1::GetScheduleByIdRequest {
                        schedule_id: id.to_string(),
                        ..Default::default()
                    }),
                )
                .await
                .map_err(map_rpc_store_err)?;
            resp.msg
                .schedule
                .into_option()
                .map(decode_schedule)
                .transpose()
                .map_err(server_error_to_store)
        }))
    }

    fn get_schedule_by_name<'a>(
        &'a self,
        unique_name: &'a str,
    ) -> PromiseFuture<'a, Option<Schedule>> {
        Box::pin(SendWrapper::new(async move {
            let client = self.client_for_store()?;
            let resp = client
                .get_schedule_by_name(
                    RpcCtx::background(),
                    Request::new(v1::GetScheduleByNameRequest {
                        unique_name: unique_name.to_owned(),
                        ..Default::default()
                    }),
                )
                .await
                .map_err(map_rpc_store_err)?;
            resp.msg
                .schedule
                .into_option()
                .map(decode_schedule)
                .transpose()
                .map_err(server_error_to_store)
        }))
    }

    fn pause_schedule(
        &self,
        req: SignedRequest<PauseScheduleRequest>,
    ) -> PromiseFuture<'_, Schedule> {
        Box::pin(SendWrapper::new(async move {
            let client = self.client_for_store()?;
            let wire_req = encode_pause_schedule_req(&req);
            let resp = client
                .pause_schedule(RpcCtx::background(), Request::new(wire_req))
                .await
                .map_err(map_rpc_store_err)?;
            require_schedule(resp.msg.schedule.into_option(), "pause_schedule")
        }))
    }

    fn resume_schedule(
        &self,
        req: SignedRequest<ResumeScheduleRequest>,
    ) -> PromiseFuture<'_, Schedule> {
        Box::pin(SendWrapper::new(async move {
            let client = self.client_for_store()?;
            let wire_req = encode_resume_schedule_req(&req);
            let resp = client
                .resume_schedule(RpcCtx::background(), Request::new(wire_req))
                .await
                .map_err(map_rpc_store_err)?;
            require_schedule(resp.msg.schedule.into_option(), "resume_schedule")
        }))
    }

    fn delete_schedule(
        &self,
        req: SignedRequest<DeleteScheduleRequest>,
    ) -> PromiseFuture<'_, Schedule> {
        Box::pin(SendWrapper::new(async move {
            let client = self.client_for_store()?;
            let wire_req = encode_delete_schedule_req(&req);
            let resp = client
                .delete_schedule(RpcCtx::background(), Request::new(wire_req))
                .await
                .map_err(map_rpc_store_err)?;
            require_schedule(resp.msg.schedule.into_option(), "delete_schedule")
        }))
    }

    fn list_schedules(&self, query: ScheduleListQuery) -> PromiseFuture<'_, SchedulePage> {
        Box::pin(SendWrapper::new(async move {
            let client = self.client_for_store()?;
            let resp = client
                .list_schedules(
                    RpcCtx::background(),
                    Request::new(encode_schedule_list_query(&query)),
                )
                .await
                .map_err(map_rpc_store_err)?;
            decode_schedule_page(resp.msg).map_err(server_error_to_store)
        }))
    }

    fn tick_schedules(&self) -> PromiseFuture<'_, TickSchedulesReport> {
        Box::pin(SendWrapper::new(async move {
            let client = self.client_for_store()?;
            let resp = client
                .tick_schedules(
                    RpcCtx::background(),
                    Request::new(v1::TickSchedulesRequest::default()),
                )
                .await
                .map_err(map_rpc_store_err)?;
            decode_tick_schedules_report(&resp.msg).map_err(server_error_to_store)
        }))
    }

    fn get_quarantine<'a>(
        &'a self,
        action_name: &'a str,
        version: &'a str,
        scope_key: &'a str,
    ) -> PromiseFuture<'a, Option<QuarantineRecord>> {
        Box::pin(SendWrapper::new(async move {
            let client = self.client_for_store()?;
            let resp = client
                .get_quarantine(
                    RpcCtx::background(),
                    Request::new(v1::GetQuarantineRequest {
                        action_name: action_name.to_owned(),
                        version: version.to_owned(),
                        scope_key: scope_key.to_owned(),
                        ..Default::default()
                    }),
                )
                .await
                .map_err(map_rpc_store_err)?;
            resp.msg
                .record
                .into_option()
                .map(decode_quarantine_record)
                .transpose()
                .map_err(server_error_to_store)
        }))
    }

    fn list_quarantines(&self, query: QuarantineListQuery) -> PromiseFuture<'_, QuarantinePage> {
        Box::pin(SendWrapper::new(async move {
            let client = self.client_for_store()?;
            let resp = client
                .list_quarantines(
                    RpcCtx::background(),
                    Request::new(encode_quarantine_list_query(&query)),
                )
                .await
                .map_err(map_rpc_store_err)?;
            decode_quarantine_page(resp.msg).map_err(server_error_to_store)
        }))
    }

    fn clear_quarantine(
        &self,
        req: SignedRequest<ClearQuarantineRequest>,
    ) -> PromiseFuture<'_, Option<QuarantineRecord>> {
        Box::pin(SendWrapper::new(async move {
            let client = self.client_for_store()?;
            let wire_req = encode_clear_quarantine_req(&req);
            let resp = client
                .clear_quarantine(RpcCtx::background(), Request::new(wire_req))
                .await
                .map_err(map_rpc_store_err)?;
            resp.msg
                .record
                .into_option()
                .map(decode_quarantine_record)
                .transpose()
                .map_err(server_error_to_store)
        }))
    }

    fn get_ancestry_latest<'a>(
        &'a self,
        ancestry_group_id: &'a str,
        exclude_promise_id: Option<PromiseId>,
    ) -> PromiseFuture<'a, AncestrySnapshot> {
        Box::pin(SendWrapper::new(async move {
            let client = self.client_for_store()?;
            let resp = client
                .get_ancestry_latest(
                    RpcCtx::background(),
                    Request::new(v1::GetAncestryLatestRequest {
                        ancestry_group_id: ancestry_group_id.to_owned(),
                        exclude_promise_id: exclude_promise_id.map(|id| id.to_string()),
                        ..Default::default()
                    }),
                )
                .await
                .map_err(map_rpc_store_err)?;
            match resp.msg.snapshot.into_option() {
                Some(wire) => decode_ancestry_snapshot(wire).map_err(server_error_to_store),
                None => Ok(AncestrySnapshot::default()),
            }
        }))
    }

    fn trigger_promise(
        &self,
        req: SignedRequest<TriggerPromiseRequest>,
    ) -> PromiseFuture<'_, TriggerOutcome> {
        Box::pin(SendWrapper::new(async move {
            let client = self.client_for_store()?;
            let wire_req = encode_trigger_promise_req(&req).map_err(server_error_to_store)?;
            let resp = client
                .trigger_promise(RpcCtx::background(), Request::new(wire_req))
                .await
                .map_err(map_rpc_store_err)?;
            decode_trigger_outcome(resp.msg.triggered, resp.msg.promise.into_option())
                .map_err(server_error_to_store)
        }))
    }

    fn get_operational_metrics(
        &self,
        query: OperationalMetricsQuery,
    ) -> PromiseFuture<'_, OperationalMetrics> {
        Box::pin(SendWrapper::new(async move {
            let client = self.client_for_store()?;
            let wire_req = encode_operational_metrics_query(&query);
            let resp = client
                .get_operational_metrics(RpcCtx::background(), Request::new(wire_req))
                .await
                .map_err(map_rpc_store_err)?;
            match resp.msg.metrics.into_option() {
                Some(wire) => Ok(decode_operational_metrics(wire)),
                None => Ok(OperationalMetrics::default()),
            }
        }))
    }

    fn list_dead_letters(&self, query: DeadLetterQuery) -> PromiseFuture<'_, DeadLetterPage> {
        Box::pin(SendWrapper::new(async move {
            let client = self.client_for_store()?;
            let wire_req = encode_dead_letter_query(&query);
            let resp = client
                .list_dead_letters(RpcCtx::background(), Request::new(wire_req))
                .await
                .map_err(map_rpc_store_err)?;
            decode_dead_letter_page(resp.msg).map_err(server_error_to_store)
        }))
    }

    fn poll_pending_task_scoped<'a>(
        &'a self,
        capabilities: &'a [(String, String)],
        worker_scope: Option<&'a str>,
    ) -> PromiseFuture<'a, Option<Promise>> {
        let caps: Vec<v1::WorkerCapability> = capabilities
            .iter()
            .map(|(action_name, version)| v1::WorkerCapability {
                action_name: action_name.clone(),
                version: version.clone(),
                ..Default::default()
            })
            .collect();
        let scope = worker_scope.map(str::to_owned);
        Box::pin(SendWrapper::new(async move {
            let client = self.client_for_store()?;
            let resp = client
                .poll_pending_task(
                    RpcCtx::background(),
                    Request::new(v1::PollPendingTaskRequest {
                        capabilities: caps,
                        worker_scope: scope,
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

    fn get_by_id_scoped<'a>(
        &'a self,
        id: PromiseId,
        worker_scope: Option<&'a str>,
    ) -> PromiseFuture<'a, Option<Promise>> {
        let scope = Some(worker_scope.unwrap_or("").to_owned());
        Box::pin(SendWrapper::new(async move {
            let client = self.client_for_store()?;
            let resp = client
                .get_by_id(
                    RpcCtx::background(),
                    Request::new(v1::GetByIdRequest {
                        promise_id: id.to_string(),
                        worker_scope: scope,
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

    fn get_by_name_scoped<'a>(
        &'a self,
        unique_name: &'a str,
        worker_scope: Option<&'a str>,
    ) -> PromiseFuture<'a, Option<Promise>> {
        let scope = Some(worker_scope.unwrap_or("").to_owned());
        Box::pin(SendWrapper::new(async move {
            let client = self.client_for_store()?;
            let resp = client
                .get_by_name(
                    RpcCtx::background(),
                    Request::new(v1::GetByNameRequest {
                        unique_name: unique_name.to_owned(),
                        worker_scope: scope,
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

    fn lock_task_scoped<'a>(
        &'a self,
        req: SignedRequest<LockTaskRequest>,
        worker_scope: Option<&'a str>,
    ) -> PromiseFuture<'a, Promise> {
        let wire_req = encode_lock_task_req_scoped(&req, Some(worker_scope.unwrap_or("")));
        Box::pin(SendWrapper::new(async move {
            let client = self.client_for_store()?;
            let resp = client
                .lock_task(RpcCtx::background(), Request::new(wire_req))
                .await
                .map_err(map_rpc_store_err)?;
            require_promise(resp.msg.promise.into_option(), "lock_task_scoped")
        }))
    }

    fn create_approval_request(
        &self,
        _req: foundation_core::durable::promises::shared::ApprovalRequest,
    ) -> PromiseFuture<'_, foundation_core::durable::promises::shared::ApprovalRequest> {
        Box::pin(async {
            Err(PromiseStoreError::Storage(String::from(
                "create_approval_request is server-internal and not exposed over RemotePromiseTransport",
            )))
        })
    }

    fn delete_pending_approval_request<'a>(
        &'a self,
        _approval_id: &'a str,
    ) -> PromiseFuture<'a, bool> {
        Box::pin(async {
            Err(PromiseStoreError::Storage(String::from(
                "delete_pending_approval_request is server-internal and not exposed over RemotePromiseTransport",
            )))
        })
    }

    fn get_approval_request<'a>(
        &'a self,
        approval_id: &'a str,
    ) -> PromiseFuture<'a, Option<foundation_core::durable::promises::shared::ApprovalRequest>>
    {
        Box::pin(SendWrapper::new(async move {
            let client = self.client_for_store()?;
            let resp = client
                .get_approval_request(
                    RpcCtx::background(),
                    Request::new(v1::GetApprovalRequest {
                        approval_id: approval_id.to_owned(),
                        caller_kind: Some(String::from("human")),
                        caller_subject: Some(String::from("remote-client")),
                        ..Default::default()
                    }),
                )
                .await;
            match resp {
                Ok(ok) => ok
                    .msg
                    .approval
                    .into_option()
                    .map(decode_approval_request)
                    .transpose()
                    .map_err(server_error_to_store),
                Err(err) => {
                    let mapped = map_rpc_store_err(err);
                    if matches!(mapped, PromiseStoreError::ApprovalNotFound(_)) {
                        Ok(None)
                    } else {
                        Err(mapped)
                    }
                }
            }
        }))
    }

    fn decide_approval<'a>(
        &'a self,
        approval_id: &'a str,
        decider_subject: &'a str,
        decision: foundation_core::durable::promises::shared::ApprovalDecision,
        _now_ms: u64,
    ) -> PromiseFuture<'a, foundation_core::durable::promises::shared::ApprovalRequest> {
        let caller = AuthPrincipal::new(PrincipalKind::Human, decider_subject);
        let wire_req = encode_decide_approval_req(approval_id, &caller, &decision);
        Box::pin(SendWrapper::new(async move {
            let client = self.client_for_store()?;
            let resp = client
                .decide_approval(RpcCtx::background(), Request::new(wire_req))
                .await
                .map_err(map_rpc_store_err)?;
            let wire = resp.msg.approval.into_option().ok_or_else(|| {
                PromiseStoreError::Storage(String::from(
                    "decide_approval response missing approval",
                ))
            })?;
            decode_approval_request(wire).map_err(server_error_to_store)
        }))
    }

    fn consume_approval(
        &self,
        _req: foundation_core::durable::promises::shared::ConsumeApprovalRequest,
    ) -> PromiseFuture<'_, foundation_core::durable::promises::shared::ApprovalRequest> {
        Box::pin(async {
            Err(PromiseStoreError::Storage(String::from(
                "consume_approval is server-internal and not exposed over RemotePromiseTransport",
            )))
        })
    }

    fn record_guard_audit(
        &self,
        _entry: foundation_core::durable::promises::shared::GuardAuditEntry,
    ) -> PromiseFuture<'_, foundation_core::durable::promises::shared::GuardAuditEntry> {
        Box::pin(async {
            Err(PromiseStoreError::Storage(String::from(
                "record_guard_audit is server-internal and not exposed over RemotePromiseTransport",
            )))
        })
    }

    fn update_guard_audit_outcome<'a>(
        &'a self,
        _audit_id: &'a str,
        _status: foundation_core::durable::promises::shared::GuardAuditStatus,
        _reason: Option<String>,
        _updated_at_ms: u64,
        _details: serde_json::Value,
    ) -> PromiseFuture<'a, foundation_core::durable::promises::shared::GuardAuditEntry> {
        Box::pin(async {
            Err(PromiseStoreError::Storage(String::from(
                "update_guard_audit_outcome is server-internal and not exposed over RemotePromiseTransport",
            )))
        })
    }

    fn list_guard_audit_entries(
        &self,
    ) -> PromiseFuture<'_, Vec<foundation_core::durable::promises::shared::GuardAuditEntry>> {
        Box::pin(async {
            Err(PromiseStoreError::Storage(String::from(
                "list_guard_audit_entries is server-internal and not exposed over RemotePromiseTransport",
            )))
        })
    }
}
