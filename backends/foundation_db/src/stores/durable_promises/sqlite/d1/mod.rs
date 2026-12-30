//! Cloudflare D1 durable promise store binding.

use std::sync::Arc;

use foundation_compact::crypto::SignatureVerifier;
use foundation_context::Ctx;
use foundation_core::durable::promises::shared::{NameLimits, PromiseConfig, PromiseStoreError};

use crate::native::D1Store;
use crate::stores::durable_promises::sqlite::SqlitePromiseStore;

/// Durable promise store backed by [`D1Store`].
pub type D1PromiseStore = SqlitePromiseStore<D1Store>;

/// Returns the default [`NameLimits`] for Cloudflare D1 storage.
#[must_use]
pub const fn default_name_limits() -> NameLimits {
    NameLimits {
        max_name_bytes: 1_024,
        max_segment_bytes: 128,
        max_nesting_depth: 32,
    }
}

/// Builds a [`D1PromiseStore`] with the default Cloudflare D1 [`NameLimits`].
///
/// # Errors
///
/// Returns [`PromiseStoreError::InvalidNameLimits`] if the limits fail validation.
pub fn new_d1_promise_store(
    query_store: Arc<D1Store>,
    ctx: Ctx,
    verifier: Arc<dyn SignatureVerifier>,
    config: PromiseConfig,
) -> Result<D1PromiseStore, PromiseStoreError> {
    SqlitePromiseStore::with_name_limits(query_store, ctx, verifier, config, default_name_limits())
}
