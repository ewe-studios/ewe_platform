//! Native module — non-wasm targets, plus wasm with the WebAssembly System
//! Interface (WASI) for `json_file`.

#[cfg(any(feature = "turso", feature = "libsql-local"))]
pub(crate) mod conn_gate;

#[cfg(feature = "turso")]
pub mod turso_backend;

#[cfg(feature = "libsql-local")]
pub mod libsql_store;

#[cfg(feature = "d1")]
pub mod d1_kvstore;

#[cfg(feature = "r2")]
pub mod r2_blobstore;

#[cfg(feature = "turso")]
pub use turso_backend::TursoStorage;

#[cfg(feature = "libsql-local")]
pub use libsql_store::LibsqlStore;

#[cfg(feature = "d1")]
pub use d1_kvstore::D1Store;

#[cfg(feature = "r2")]
pub use r2_blobstore::R2Store;

#[cfg(all(feature = "rusqlite", not(target_family = "wasm")))]
mod rusqlite_store;
#[cfg(all(feature = "rusqlite", not(target_family = "wasm")))]
pub use rusqlite_store::RusqliteStore;

#[cfg(all(not(target_arch = "wasm32"), feature = "postgres"))]
pub mod postgres_store;
#[cfg(all(not(target_arch = "wasm32"), feature = "postgres"))]
pub use postgres_store::PostgresStore;

pub mod json_file;
#[cfg(feature = "libsql-local")]
pub mod rows_stream;

pub use json_file::*;
#[cfg(feature = "libsql-local")]
pub use rows_stream::*;

use crate::core::state::file::FileStateStore;
use crate::core::state::traits::StateStore;
use std::path::Path;

/// Select a state store backend based on environment configuration.
///
/// Priority (first match wins):
///   1. D1 — if `DEPLOYMENT_D1_DATABASE_ID` is set
///   2. R2 — if `DEPLOYMENT_R2_BUCKET` is set
///   3. Turso remote — if `TURSO_DATABASE_URL` is set
///   4. libsql with sync — if `LIBSQL_TURSO_URL` is set
///   5. libsql local — if `LIBSQL_LOCAL_PATH` or `DEPLOYMENT_STATE_DB` is set
///   6. JSON files — default fallback
///
/// All stores are namespaced by project and stage to prevent state collisions
/// between different projects or stages sharing the same backend infrastructure.
///
/// # Errors
///
/// Returns an error if the selected backend fails to initialize.
/// Replica configuration requires the `libsql` feature.
///
/// The libsql backend opens (and may sync) its database here, so this is
/// `async`; a sync entry point awaits it through `block_on_future` /
/// `.block()` behind `blocking_boundary!`.
#[cfg_attr(
    not(feature = "libsql-local"),
    allow(
        clippy::unused_async,
        reason = "only the libsql backend awaits; the signature is the same for every feature set"
    )
)]
pub async fn create_state_store(
    project: &str,
    project_dir: &Path,
    _provider: &str,
    stage: &str,
    ctx: foundation_context::Ctx,
) -> Result<Box<dyn StateStore>, crate::core::errors::StorageError> {
    // Only the libsql backend reads the context.
    #[cfg(not(feature = "libsql-local"))]
    let _ = &ctx;
    #[cfg(feature = "d1")]
    if std::env::var("DEPLOYMENT_D1_DATABASE_ID").is_ok() {
        return Ok(Box::new(D1Store::from_env_state(project, stage)?));
    }

    #[cfg(feature = "r2")]
    if std::env::var("DEPLOYMENT_R2_BUCKET").is_ok() {
        return Ok(Box::new(R2Store::from_env_state(project, stage)?));
    }

    #[cfg(feature = "libsql-local")]
    if std::env::var("TURSO_DATABASE_URL").is_ok()
        || std::env::var("LIBSQL_TURSO_URL").is_ok()
        || std::env::var("LIBSQL_LOCAL_PATH").is_ok()
        || std::env::var("DEPLOYMENT_STATE_DB").is_ok()
        || project_dir.join(".deployment/state.db").exists()
    {
        let store = LibsqlStore::from_env_state(project_dir, project, stage, ctx).await?;
        return Ok(Box::new(store));
    }

    Ok(Box::new(FileStateStore::new(project_dir, project, stage)))
}
