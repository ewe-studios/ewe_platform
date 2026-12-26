//! In-memory [`PromiseStore`] implementation backed by a mutex-guarded state map.

use crate::durable::promises::shared::error::PromiseStoreError;
use crate::durable::promises::shared::store::{PromiseFuture, PromiseStore};
use crate::durable::promises::shared::types::{
    CancelPromiseRequest, CreatePromiseRequest, CreateTaskRequest, LockTaskRequest, Promise,
    PromiseConfig, PromiseId, ReleaseLockRequest, RenewLeaseRequest, SettlePromiseRequest,
    SettleTaskRequest, SignedRequest,
};
use foundation_compact::crypto::SignatureVerifier;
use foundation_context::sync::Mutex;
use foundation_context::Ctx;
use std::collections::BTreeMap;
use std::sync::Arc;

#[derive(Default)]
struct MemoryState {
    _promises_by_id: BTreeMap<PromiseId, Promise>,
    _ids_by_name: BTreeMap<String, PromiseId>,
}

/// In-memory durable promise and task store.
///
/// Uses the clock from [`Ctx`] for all deadline and lease calculations.
pub struct MemoryPromiseStore {
    _ctx: Ctx,
    _verifier: Arc<dyn SignatureVerifier>,
    config: PromiseConfig,
    _state: Mutex<MemoryState>,
}

impl MemoryPromiseStore {
    /// Builds a new empty in-memory promise store.
    #[must_use]
    pub fn new(
        ctx: &Ctx,
        verifier: Arc<dyn SignatureVerifier>,
        config: PromiseConfig,
    ) -> Self {
        Self {
            _ctx: ctx.fork(),
            _verifier: verifier,
            config,
            _state: Mutex::new(MemoryState::default()),
        }
    }

    /// Returns the active store configuration.
    #[must_use]
    pub const fn config(&self) -> &PromiseConfig {
        &self.config
    }
}

fn not_implemented<T>() -> PromiseFuture<'static, T> {
    Box::pin(async { Err(PromiseStoreError::Storage(String::from("not yet implemented"))) })
}

impl PromiseStore for MemoryPromiseStore {
    fn create_promise(
        &self,
        _req: SignedRequest<CreatePromiseRequest>,
    ) -> PromiseFuture<'_, Promise> {
        not_implemented()
    }

    fn create_task(&self, _req: SignedRequest<CreateTaskRequest>) -> PromiseFuture<'_, Promise> {
        not_implemented()
    }

    fn get_by_name<'a>(&'a self, _unique_name: &'a str) -> PromiseFuture<'a, Option<Promise>> {
        not_implemented()
    }

    fn get_by_id(&self, _id: PromiseId) -> PromiseFuture<'_, Option<Promise>> {
        not_implemented()
    }

    fn lock_task(&self, _req: SignedRequest<LockTaskRequest>) -> PromiseFuture<'_, Promise> {
        not_implemented()
    }

    fn renew_lease(&self, _req: SignedRequest<RenewLeaseRequest>) -> PromiseFuture<'_, Promise> {
        not_implemented()
    }

    fn release_lock(&self, _req: SignedRequest<ReleaseLockRequest>) -> PromiseFuture<'_, Promise> {
        not_implemented()
    }

    fn expire_lease(&self, _id: PromiseId) -> PromiseFuture<'_, Promise> {
        not_implemented()
    }

    fn settle_promise(
        &self,
        _req: SignedRequest<SettlePromiseRequest>,
    ) -> PromiseFuture<'_, Promise> {
        not_implemented()
    }

    fn settle_task(&self, _req: SignedRequest<SettleTaskRequest>) -> PromiseFuture<'_, Promise> {
        not_implemented()
    }

    fn cancel(&self, _req: SignedRequest<CancelPromiseRequest>) -> PromiseFuture<'_, Promise> {
        not_implemented()
    }

    fn expire_deadline(&self, _id: PromiseId) -> PromiseFuture<'_, Promise> {
        not_implemented()
    }
}
