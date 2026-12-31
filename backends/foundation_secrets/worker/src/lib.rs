//! Thin deployable Cloudflare Worker and SQLite Durable Objects entry point
//! for `foundation_secrets`.
//!
//! Each Durable Object wrapper delegates directly to
//! `foundation_secrets::worker::{VaultRegistryDo, SecretsVaultDo}`, and the
//! fetch entry point delegates to `foundation_secrets::worker::SecretsEdgeRouter`.

#![cfg(target_family = "wasm")]

use foundation_secrets::worker::{
    SecretsEdgeRouter, SecretsVaultDo as GenericSecretsVaultDo,
    VaultRegistryDo as GenericVaultRegistryDo,
};
use worker::{
    durable_object, event, Context, DurableObject, Env, Request, Response, Result, State,
};

/// Singleton SQLite Durable Object that stores the named vault registry.
#[durable_object]
pub struct VaultRegistryDo {
    inner: GenericVaultRegistryDo,
}

impl DurableObject for VaultRegistryDo {
    fn new(state: State, env: Env) -> Self {
        console_error_panic_hook::set_once();
        Self {
            inner: GenericVaultRegistryDo::new(state, env),
        }
    }

    async fn fetch(&self, req: Request) -> Result<Response> {
        self.inner.fetch(req).await
    }
}

/// Isolated per-vault SQLite Durable Object keyed by validated vault name.
#[durable_object]
pub struct SecretsVaultDo {
    inner: GenericSecretsVaultDo,
}

impl DurableObject for SecretsVaultDo {
    fn new(state: State, env: Env) -> Self {
        console_error_panic_hook::set_once();
        Self {
            inner: GenericSecretsVaultDo::new(state, env),
        }
    }

    async fn fetch(&self, req: Request) -> Result<Response> {
        self.inner.fetch(req).await
    }
}

/// Cloudflare Worker fetch entry point delegating to [`SecretsEdgeRouter`].
#[event(fetch)]
async fn fetch(req: Request, env: Env, _ctx: Context) -> Result<Response> {
    console_error_panic_hook::set_once();
    SecretsEdgeRouter::new().fetch(&env, req).await
}
