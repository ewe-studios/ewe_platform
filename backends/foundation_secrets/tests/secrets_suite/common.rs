//! Shared test helpers with deterministic clock and entropy.

#![cfg(not(target_arch = "wasm32"))]

use std::sync::Arc;
use std::time::Duration;

use foundation_context::Ctx;
use foundation_core::valtron::SimulatedClock;
use foundation_db::TursoStorage;
use foundation_secrets::{KekSealer, KeySealer, SqlSecretVaultStore};

/// Build a deterministic [`Ctx`] backed by a [`SimulatedClock`] and fixed seed.
pub fn test_ctx(seed: u64) -> (Ctx, Arc<SimulatedClock>) {
    let clock = Arc::new(SimulatedClock::new(Duration::ZERO));
    let ctx = Ctx::with_seed(
        Arc::clone(&clock) as Arc<dyn foundation_context::Clock>,
        seed,
    );
    (ctx, clock)
}

/// Build a [`KekSealer`] using the injected [`Env`](foundation_context::env::Env) in `ctx`.
pub fn test_sealer(kek_id: &str, key_byte: u8, ctx: &Ctx) -> Arc<dyn KeySealer> {
    let env = ctx.require_env().expect("test ctx has Env");
    Arc::new(KekSealer::new(kek_id, [key_byte; 32], (*env).clone()))
}

/// Open an in-memory SQLite/Turso [`QueryStore`](foundation_db::QueryStore) and
/// initialize the secrets schema.
pub async fn test_turso_store() -> Arc<TursoStorage> {
    let storage = TursoStorage::open(":memory:", Ctx::host())
        .await
        .expect("open in-memory turso storage");
    let store = Arc::new(storage);
    let vault_store = SqlSecretVaultStore::new(Arc::clone(&store));
    vault_store
        .init_schema()
        .await
        .expect("init secrets schema");
    store
}
