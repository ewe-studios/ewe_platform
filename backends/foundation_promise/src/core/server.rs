//! Authoritative [`PromiseServer`] wrapping any [`PromiseStore`].

use crate::core::config::{
    PromiseServerConfig, PromiseServerError, RegisterWorkerPayload, WorkerRegistration,
};
use foundation_compact::crypto::SignatureVerifier;
use foundation_context::Ctx;
use foundation_core::durable::promises::shared::{
    AuditEventPage, AuditEventQuery, CancelPromiseRequest, CreateOutcome, CreatePromiseRequest,
    CreateTaskRequest, LockTaskRequest, Promise, PromiseId, PromiseStore, ReleaseLockRequest,
    RenewLeaseRequest, SettlePromiseRequest, SettleTaskRequest, SignedRequest,
    UpdateDocumentRequest,
};
use std::sync::Arc;

/// Authoritative, WebAssembly-safe durable promise server core.
pub struct PromiseServer<S: PromiseStore> {
    store: Arc<S>,
    _ctx: Ctx,
    _verifier: Arc<dyn SignatureVerifier>,
    config: PromiseServerConfig,
}

impl<S: PromiseStore> PromiseServer<S> {
    /// Builds a new [`PromiseServer`] over `store`, `ctx`, `verifier`, and `config`.
    #[must_use]
    pub fn new(
        store: Arc<S>,
        ctx: Ctx,
        verifier: Arc<dyn SignatureVerifier>,
        config: PromiseServerConfig,
    ) -> Self {
        Self {
            store,
            _ctx: ctx,
            _verifier: verifier,
            config,
        }
    }

    /// Returns a shared reference to the underlying [`PromiseStore`].
    #[must_use]
    pub const fn store(&self) -> &Arc<S> {
        &self.store
    }

    /// Returns the active [`PromiseServerConfig`].
    #[must_use]
    pub const fn config(&self) -> &PromiseServerConfig {
        &self.config
    }

    /// Creates a taskless promise idempotently from a signed request.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseServerError`] when verification or storage fails.
    #[allow(clippy::unused_async)]
    pub async fn create_promise(
        &self,
        _req: SignedRequest<CreatePromiseRequest>,
    ) -> Result<CreateOutcome, PromiseServerError> {
        todo!("Story 7 Step 2")
    }

    /// Atomically creates a task-backed promise idempotently from a signed request.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseServerError`] when verification, capability gating, or storage fails.
    #[allow(clippy::unused_async)]
    pub async fn create_task(
        &self,
        _req: SignedRequest<CreateTaskRequest>,
    ) -> Result<CreateOutcome, PromiseServerError> {
        todo!("Story 7 Step 2")
    }

    /// Reads one promise by deterministic [`PromiseId`].
    ///
    /// # Errors
    ///
    /// Returns [`PromiseServerError`] when storage fails.
    #[allow(clippy::unused_async)]
    pub async fn get_by_id(&self, _id: PromiseId) -> Result<Option<Promise>, PromiseServerError> {
        todo!("Story 7 Step 2")
    }

    /// Reads one promise by `unique_name`.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseServerError`] when storage fails.
    #[allow(clippy::unused_async)]
    pub async fn get_by_name(
        &self,
        _unique_name: &str,
    ) -> Result<Option<Promise>, PromiseServerError> {
        todo!("Story 7 Step 2")
    }

    /// Claims a `Pending` or `Unlocked` task exclusively for the signed worker.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseServerError`] when verification or storage fails.
    #[allow(clippy::unused_async)]
    pub async fn lock_task(
        &self,
        _req: SignedRequest<LockTaskRequest>,
    ) -> Result<Promise, PromiseServerError> {
        todo!("Story 7 Step 2")
    }

    /// Renews the active lease of a locked task for the owning worker.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseServerError`] when verification or storage fails.
    #[allow(clippy::unused_async)]
    pub async fn renew_lease(
        &self,
        _req: SignedRequest<RenewLeaseRequest>,
    ) -> Result<Promise, PromiseServerError> {
        todo!("Story 7 Step 2")
    }

    /// Voluntarily releases the active lock held by the owning worker.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseServerError`] when verification or storage fails.
    #[allow(clippy::unused_async)]
    pub async fn release_lock(
        &self,
        _req: SignedRequest<ReleaseLockRequest>,
    ) -> Result<Promise, PromiseServerError> {
        todo!("Story 7 Step 2")
    }

    /// Runs server-clock lease expiry for one promise identifier.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseServerError`] when storage fails.
    #[allow(clippy::unused_async)]
    pub async fn expire_lease(&self, _id: PromiseId) -> Result<Promise, PromiseServerError> {
        todo!("Story 7 Step 2")
    }

    /// Settles a taskless promise into `Resolved` or `RejectedFailed`.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseServerError`] when verification or storage fails.
    #[allow(clippy::unused_async)]
    pub async fn settle_promise(
        &self,
        _req: SignedRequest<SettlePromiseRequest>,
    ) -> Result<Promise, PromiseServerError> {
        todo!("Story 7 Step 2")
    }

    /// Atomically settles a locked task and its linked promise.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseServerError`] when verification or storage fails.
    #[allow(clippy::unused_async)]
    pub async fn settle_task(
        &self,
        _req: SignedRequest<SettleTaskRequest>,
    ) -> Result<Promise, PromiseServerError> {
        todo!("Story 7 Step 2")
    }

    /// Cancels a promise and cascades to pending descendants.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseServerError`] when verification or storage fails.
    #[allow(clippy::unused_async)]
    pub async fn cancel(
        &self,
        _req: SignedRequest<CancelPromiseRequest>,
    ) -> Result<Promise, PromiseServerError> {
        todo!("Story 7 Step 2")
    }

    /// Runs server-clock deadline expiry for one promise identifier.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseServerError`] when storage fails.
    #[allow(clippy::unused_async)]
    pub async fn expire_deadline(&self, _id: PromiseId) -> Result<Promise, PromiseServerError> {
        todo!("Story 7 Step 2")
    }

    /// Updates or clears the attached document on a pending promise.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseServerError`] when verification or storage fails.
    #[allow(clippy::unused_async)]
    pub async fn update_document(
        &self,
        _req: SignedRequest<UpdateDocumentRequest>,
    ) -> Result<Promise, PromiseServerError> {
        todo!("Story 7 Step 2")
    }

    /// Lists append-only audit events matching `query` in strict ascending `seq` order.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseServerError`] when storage fails.
    #[allow(clippy::unused_async)]
    pub async fn list_audit_events(
        &self,
        _query: AuditEventQuery,
    ) -> Result<AuditEventPage, PromiseServerError> {
        todo!("Story 7 Step 2")
    }

    /// Registers a signed worker and its `(action_name, version)` capabilities with a TTL lease.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseServerError`] when verification or capacity checks fail.
    #[allow(clippy::unused_async)]
    pub async fn register_worker(
        &self,
        _req: SignedRequest<RegisterWorkerPayload>,
    ) -> Result<WorkerRegistration, PromiseServerError> {
        todo!("Story 7 Step 2")
    }

    /// Lists active non-expired worker registrations.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseServerError`] when the registry lock fails.
    #[allow(clippy::unused_async)]
    pub async fn list_worker_capabilities(
        &self,
    ) -> Result<Vec<WorkerRegistration>, PromiseServerError> {
        todo!("Story 7 Step 2")
    }

    /// Returns one claimable pending or unlocked task matching one of `capabilities`.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseServerError`] when storage fails.
    #[allow(clippy::unused_async)]
    pub async fn poll_pending_task(
        &self,
        _capabilities: &[(String, String)],
    ) -> Result<Option<Promise>, PromiseServerError> {
        todo!("Story 7 Step 2")
    }

    /// Waits for `id` to reach a terminal state and returns the settled [`Promise`].
    ///
    /// # Errors
    ///
    /// Returns [`PromiseServerError`] when storage fails.
    #[allow(clippy::unused_async)]
    pub async fn watch_promise(&self, _id: PromiseId) -> Result<Promise, PromiseServerError> {
        todo!("Story 7 Step 2")
    }
}
