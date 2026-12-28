//! Remote [`PromiseTransport`] implementation over any [`foundation_connectrpc::Transport`].

use crate::core::config::{PromiseServerError, RegisterWorkerPayload, WorkerRegistration};
use foundation_connectrpc::Transport;
use foundation_core::durable::promises::shared::{
    AuditEventPage, AuditEventQuery, CancelPromiseRequest, CreateOutcome, CreatePromiseRequest,
    CreateTaskRequest, LockTaskRequest, NameLimits, Promise, PromiseFuture, PromiseId,
    PromiseTransport, ReleaseLockRequest, RenewLeaseRequest, SettlePromiseRequest,
    SettleTaskRequest, SignedRequest, UpdateDocumentRequest,
};
use std::sync::Arc;

/// Configuration for [`RemotePromiseTransport`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RemotePromiseTransportConfig {
    /// Naming limits enforced locally before sending requests.
    pub name_limits: NameLimits,
}

impl RemotePromiseTransportConfig {
    /// Overrides the local [`NameLimits`].
    #[must_use]
    pub const fn with_name_limits(mut self, name_limits: NameLimits) -> Self {
        self.name_limits = name_limits;
        self
    }
}

/// [`PromiseTransport`] backed by a `ConnectRPC` [`Transport`].
pub struct RemotePromiseTransport {
    _transport: Arc<dyn Transport>,
    config: RemotePromiseTransportConfig,
}

impl RemotePromiseTransport {
    /// Builds a new [`RemotePromiseTransport`] over `transport` with `config`.
    #[must_use]
    pub fn new(transport: Arc<dyn Transport>, config: RemotePromiseTransportConfig) -> Self {
        Self {
            _transport: transport,
            config,
        }
    }

    /// Builds a new [`RemotePromiseTransport`] using default configuration.
    #[must_use]
    pub fn with_default_config(transport: Arc<dyn Transport>) -> Self {
        Self::new(transport, RemotePromiseTransportConfig::default())
    }

    /// Registers a signed worker and its capabilities on the remote server.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseServerError`] when the RPC call fails.
    #[allow(clippy::unused_async)]
    pub async fn register_worker(
        &self,
        _req: SignedRequest<RegisterWorkerPayload>,
    ) -> Result<WorkerRegistration, PromiseServerError> {
        todo!("Story 7 Step 2")
    }

    /// Lists active non-expired worker registrations from the remote server.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseServerError`] when the RPC call fails.
    #[allow(clippy::unused_async)]
    pub async fn list_worker_capabilities(
        &self,
    ) -> Result<Vec<WorkerRegistration>, PromiseServerError> {
        todo!("Story 7 Step 2")
    }
}

impl PromiseTransport for RemotePromiseTransport {
    fn name_limits(&self) -> NameLimits {
        self.config.name_limits
    }

    fn create_promise(
        &self,
        _req: SignedRequest<CreatePromiseRequest>,
    ) -> PromiseFuture<'_, CreateOutcome> {
        Box::pin(async move { todo!("Story 7 Step 2") })
    }

    fn create_task(
        &self,
        _req: SignedRequest<CreateTaskRequest>,
    ) -> PromiseFuture<'_, CreateOutcome> {
        Box::pin(async move { todo!("Story 7 Step 2") })
    }

    fn get_by_name<'a>(&'a self, _unique_name: &'a str) -> PromiseFuture<'a, Option<Promise>> {
        Box::pin(async move { todo!("Story 7 Step 2") })
    }

    fn get_by_id(&self, _id: PromiseId) -> PromiseFuture<'_, Option<Promise>> {
        Box::pin(async move { todo!("Story 7 Step 2") })
    }

    fn lock_task(&self, _req: SignedRequest<LockTaskRequest>) -> PromiseFuture<'_, Promise> {
        Box::pin(async move { todo!("Story 7 Step 2") })
    }

    fn renew_lease(&self, _req: SignedRequest<RenewLeaseRequest>) -> PromiseFuture<'_, Promise> {
        Box::pin(async move { todo!("Story 7 Step 2") })
    }

    fn release_lock(&self, _req: SignedRequest<ReleaseLockRequest>) -> PromiseFuture<'_, Promise> {
        Box::pin(async move { todo!("Story 7 Step 2") })
    }

    fn expire_lease(&self, _id: PromiseId) -> PromiseFuture<'_, Promise> {
        Box::pin(async move { todo!("Story 7 Step 2") })
    }

    fn settle_promise(
        &self,
        _req: SignedRequest<SettlePromiseRequest>,
    ) -> PromiseFuture<'_, Promise> {
        Box::pin(async move { todo!("Story 7 Step 2") })
    }

    fn settle_task(&self, _req: SignedRequest<SettleTaskRequest>) -> PromiseFuture<'_, Promise> {
        Box::pin(async move { todo!("Story 7 Step 2") })
    }

    fn cancel(&self, _req: SignedRequest<CancelPromiseRequest>) -> PromiseFuture<'_, Promise> {
        Box::pin(async move { todo!("Story 7 Step 2") })
    }

    fn expire_deadline(&self, _id: PromiseId) -> PromiseFuture<'_, Promise> {
        Box::pin(async move { todo!("Story 7 Step 2") })
    }

    fn update_document(
        &self,
        _req: SignedRequest<UpdateDocumentRequest>,
    ) -> PromiseFuture<'_, Promise> {
        Box::pin(async move { todo!("Story 7 Step 2") })
    }

    fn wait_settled(&self, _id: PromiseId) -> PromiseFuture<'_, Promise> {
        Box::pin(async move { todo!("Story 7 Step 2") })
    }

    fn list_audit_events(&self, _query: AuditEventQuery) -> PromiseFuture<'_, AuditEventPage> {
        Box::pin(async move { todo!("Story 7 Step 2") })
    }

    fn poll_pending_task(
        &self,
        _capabilities: &[(String, String)],
    ) -> PromiseFuture<'_, Option<Promise>> {
        Box::pin(async move { todo!("Story 7 Step 2") })
    }
}
