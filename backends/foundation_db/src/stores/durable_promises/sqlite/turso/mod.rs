//! Turso durable promise store binding.

use std::sync::Arc;

use foundation_compact::crypto::SignatureVerifier;
use foundation_context::Ctx;
use foundation_core::durable::promises::shared::{NameLimits, PromiseConfig, PromiseStoreError};

use crate::native::TursoStorage;
use crate::stores::durable_promises::sqlite::SqlitePromiseStore;

/// Durable promise store backed by [`TursoStorage`].
pub type TursoPromiseStore = SqlitePromiseStore<TursoStorage>;

/// Returns the default [`NameLimits`] for Turso SQLite storage.
#[must_use]
pub const fn default_name_limits() -> NameLimits {
    NameLimits {
        max_name_bytes: 1_024,
        max_segment_bytes: 128,
        max_nesting_depth: 32,
    }
}

/// Builds a [`TursoPromiseStore`] with the default Turso [`NameLimits`].
///
/// # Errors
///
/// Returns [`PromiseStoreError::InvalidNameLimits`] if the limits fail validation.
pub fn new_turso_promise_store(
    query_store: Arc<TursoStorage>,
    ctx: Ctx,
    verifier: Arc<dyn SignatureVerifier>,
    config: PromiseConfig,
) -> Result<TursoPromiseStore, PromiseStoreError> {
    SqlitePromiseStore::with_name_limits(query_store, ctx, verifier, config, default_name_limits())
}
