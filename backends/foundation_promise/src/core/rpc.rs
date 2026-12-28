//! `ConnectRPC` service adapter exposing [`PromiseServer`] over Connect, `gRPC`, and `gRPC-Web`.

use crate::core::server::PromiseServer;
use foundation_connectrpc::Router;
use foundation_core::durable::promises::shared::PromiseStore;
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

/// Builds a [`Router`] with `PromiseService` registered against `server`.
#[must_use]
pub fn promise_router<S: PromiseStore + 'static>(_server: Arc<PromiseServer<S>>) -> Router {
    todo!("Story 7 Step 2")
}
