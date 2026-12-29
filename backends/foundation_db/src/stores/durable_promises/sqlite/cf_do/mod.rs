//! Cloudflare Durable Object (DO) SQLite durable promise store binding.

use std::sync::Arc;

use foundation_compact::crypto::SignatureVerifier;
use foundation_context::Ctx;
use foundation_core::durable::promises::shared::{NameLimits, PromiseConfig, PromiseStoreError};

use crate::core::do_sql::DoSqlStore;
use crate::stores::durable_promises::sqlite::SqlitePromiseStore;

/// Durable promise store backed by [`DoSqlStore`].
pub type CfDoPromiseStore = SqlitePromiseStore<DoSqlStore>;

/// Returns the default [`NameLimits`] for Cloudflare Durable Object SQLite storage.
#[must_use]
pub const fn default_name_limits() -> NameLimits {
    NameLimits {
        max_name_bytes: 1_024,
        max_segment_bytes: 128,
        max_nesting_depth: 32,
    }
}

/// Builds a [`CfDoPromiseStore`] with the default Durable Object [`NameLimits`].
///
/// # Errors
///
/// Returns [`PromiseStoreError::InvalidNameLimits`] if the limits fail validation.
pub fn new_cf_do_promise_store(
    query_store: Arc<DoSqlStore>,
    ctx: Ctx,
    verifier: Arc<dyn SignatureVerifier>,
    config: PromiseConfig,
) -> Result<CfDoPromiseStore, PromiseStoreError> {
    SqlitePromiseStore::with_name_limits(query_store, ctx, verifier, config, default_name_limits())
}
