//! Valtron runtime wrapper for durable promises and tasks.
//!
//! The core types and [`PromiseStore`] live in [`crate::durable::promises::shared`] with no
//! Valtron dependency. This module pairs a [`PromiseStore`] with a Valtron [`Ctx`].

use crate::durable::promises::shared::{
    CancelPromiseRequest, CreatePromiseRequest, CreateTaskRequest, LockTaskRequest, Promise,
    PromiseId, PromiseStore, PromiseStoreError, ReleaseLockRequest, RenewLeaseRequest,
    SettlePromiseRequest, SettleTaskRequest, SignedRequest,
};
use crate::valtron::Ctx;
use std::sync::Arc;

/// Valtron-integrated handle over any [`PromiseStore`].
#[derive(Clone)]
pub struct DurablePromises<S: PromiseStore> {
    store: Arc<S>,
    ctx: Ctx,
}

impl<S: PromiseStore> DurablePromises<S> {
    /// Builds a Valtron durable promises handle.
    #[must_use]
    pub fn new(store: Arc<S>, ctx: Ctx) -> Self {
        Self { store, ctx }
    }

    /// Borrows the underlying store.
    #[must_use]
    pub fn store(&self) -> &S {
        self.store.as_ref()
    }

    /// Borrows the Valtron context.
    #[must_use]
    pub const fn ctx(&self) -> &Ctx {
        &self.ctx
    }

    /// Creates a taskless promise idempotently by `unique_name`.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseStoreError`] when validation, signature check, or storage fails.
    pub async fn create_promise(
        &self,
        req: SignedRequest<CreatePromiseRequest>,
    ) -> Result<Promise, PromiseStoreError> {
        self.store.create_promise(req).await
    }

    /// Atomically creates a promise and linked task idempotently by `unique_name`.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseStoreError`] when validation, signature check, or storage fails.
    pub async fn create_task(
        &self,
        req: SignedRequest<CreateTaskRequest>,
    ) -> Result<Promise, PromiseStoreError> {
        self.store.create_task(req).await
    }

    /// Reads a promise by `unique_name`.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseStoreError`] when storage fails.
    pub async fn get_by_name(
        &self,
        unique_name: &str,
    ) -> Result<Option<Promise>, PromiseStoreError> {
        self.store.get_by_name(unique_name).await
    }

    /// Reads a promise by its deterministic [`PromiseId`].
    ///
    /// # Errors
    ///
    /// Returns [`PromiseStoreError`] when storage fails.
    pub async fn get_by_id(&self, id: PromiseId) -> Result<Option<Promise>, PromiseStoreError> {
        self.store.get_by_id(id).await
    }

    /// Claims a `Pending` or `Unlocked` task exclusively for the signed worker.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseStoreError`] when locking fails.
    pub async fn lock_task(
        &self,
        req: SignedRequest<LockTaskRequest>,
    ) -> Result<Promise, PromiseStoreError> {
        self.store.lock_task(req).await
    }

    /// Extends the active lease of a `Locked` or `Blocked` task.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseStoreError`] when renewal fails.
    pub async fn renew_lease(
        &self,
        req: SignedRequest<RenewLeaseRequest>,
    ) -> Result<Promise, PromiseStoreError> {
        self.store.renew_lease(req).await
    }

    /// Voluntarily releases the active lock held by the owning worker.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseStoreError`] when release fails.
    pub async fn release_lock(
        &self,
        req: SignedRequest<ReleaseLockRequest>,
    ) -> Result<Promise, PromiseStoreError> {
        self.store.release_lock(req).await
    }

    /// Processes server-side lease expiry.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseStoreError`] when the promise does not exist or expiry fails.
    pub async fn expire_lease(&self, id: PromiseId) -> Result<Promise, PromiseStoreError> {
        self.store.expire_lease(id).await
    }

    /// Settles a taskless promise into `Resolved` or `RejectedFailed`.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseStoreError`] when settlement fails.
    pub async fn settle_promise(
        &self,
        req: SignedRequest<SettlePromiseRequest>,
    ) -> Result<Promise, PromiseStoreError> {
        self.store.settle_promise(req).await
    }

    /// Atomically settles a locked task and its linked promise.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseStoreError`] when settlement fails.
    pub async fn settle_task(
        &self,
        req: SignedRequest<SettleTaskRequest>,
    ) -> Result<Promise, PromiseStoreError> {
        self.store.settle_task(req).await
    }

    /// Cancels a promise and cascades downward to still-pending descendants only.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseStoreError`] when cancellation fails.
    pub async fn cancel(
        &self,
        req: SignedRequest<CancelPromiseRequest>,
    ) -> Result<Promise, PromiseStoreError> {
        self.store.cancel(req).await
    }

    /// Processes server-side deadline expiry.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseStoreError`] when the promise does not exist or expiry fails.
    pub async fn expire_deadline(&self, id: PromiseId) -> Result<Promise, PromiseStoreError> {
        self.store.expire_deadline(id).await
    }
}
