//! Libsql durable promise store binding.

use std::sync::Arc;

use foundation_compact::crypto::SignatureVerifier;
use foundation_context::Ctx;
use foundation_core::durable::promises::shared::{NameLimits, PromiseConfig, PromiseStoreError};

use crate::native::LibsqlStore;
use crate::stores::durable_promises::sqlite::SqlitePromiseStore;

/// Durable promise store backed by [`LibsqlStore`].
pub type LibsqlPromiseStore = SqlitePromiseStore<LibsqlStore>;

/// Returns the default [`NameLimits`] for Libsql SQLite storage.
#[must_use]
pub const fn default_name_limits() -> NameLimits {
    NameLimits {
        max_name_bytes: 1_024,
        max_segment_bytes: 128,
        max_nesting_depth: 32,
    }
}

/// Builds a [`LibsqlPromiseStore`] with the default Libsql [`NameLimits`].
///
/// # Errors
///
/// Returns [`PromiseStoreError::InvalidNameLimits`] if the limits fail validation.
pub fn new_libsql_promise_store(
    query_store: Arc<LibsqlStore>,
    ctx: Ctx,
    verifier: Arc<dyn SignatureVerifier>,
    config: PromiseConfig,
) -> Result<LibsqlPromiseStore, PromiseStoreError> {
    SqlitePromiseStore::with_name_limits(query_store, ctx, verifier, config, default_name_limits())
}
