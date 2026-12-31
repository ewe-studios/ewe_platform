//! Durable Object types for the Cloudflare Worker example.

use crate::{action_registry, ensure_pool};
use foundation_compact::crypto::{Ed25519ActorSigner, Ed25519SignatureVerifier};
use foundation_durables::promises::{
    PromiseServerDo as GenericPromiseServerDo, PromiseWorkerDo as GenericPromiseWorkerDo,
};
use std::sync::Arc;
use worker::{durable_object, DurableObject, Env, Request, Response, State};

const DEFAULT_SIGNING_SECRET: &str = "cf-promise-example-secret-v1";

fn signing_secret(env: &Env) -> String {
    env.var("PROMISE_SIGNING_SECRET")
        .map(|val| val.to_string())
        .unwrap_or_else(|_| String::from(DEFAULT_SIGNING_SECRET))
}

/// Authoritative promise server Durable Object that delegates to [`GenericPromiseServerDo`].
#[durable_object]
pub struct PromiseServerDo {
    inner: GenericPromiseServerDo,
}

impl DurableObject for PromiseServerDo {
    fn new(state: State, env: Env) -> Self {
        ensure_pool();
        let verifier = Arc::new(Ed25519SignatureVerifier::new());
        let ctx = foundation_core::env::host();
        Self {
            inner: GenericPromiseServerDo::new(state, env, ctx, verifier),
        }
    }

    async fn fetch(&self, req: Request) -> worker::Result<Response> {
        self.inner.fetch(req).await
    }

    async fn alarm(&self) -> worker::Result<Response> {
        self.inner.alarm().await
    }
}

/// Worker pool Durable Object that delegates to [`GenericPromiseWorkerDo`].
#[durable_object]
pub struct PromiseWorkerDo {
    inner: GenericPromiseWorkerDo,
}

impl DurableObject for PromiseWorkerDo {
    fn new(state: State, env: Env) -> Self {
        ensure_pool();
        let worker_id = state
            .id()
            .name()
            .unwrap_or_else(|| String::from("worker-default"));
        let signer = Arc::new(Ed25519ActorSigner::from_name_with_secret(
            &worker_id,
            signing_secret(&env).as_bytes(),
        ));
        let ctx = foundation_core::env::host();
        Self {
            inner: GenericPromiseWorkerDo::new(
                state,
                env,
                ctx,
                worker_id,
                signer,
                action_registry(),
            ),
        }
    }

    async fn fetch(&self, req: Request) -> worker::Result<Response> {
        self.inner.fetch(req).await
    }

    async fn alarm(&self) -> worker::Result<Response> {
        self.inner.alarm().await
    }
}
