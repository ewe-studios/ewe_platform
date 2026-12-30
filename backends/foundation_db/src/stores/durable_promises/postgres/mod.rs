//! PostgreSQL migrations, store implementation, and engine binding for durable promises.

pub mod migrations;
pub mod store;

pub use store::PostgresPromiseStore;

#[cfg(all(not(target_arch = "wasm32"), feature = "postgres"))]
mod binding {
    use std::sync::Arc;

    use foundation_compact::crypto::SignatureVerifier;
    use foundation_context::Ctx;
    use foundation_core::durable::promises::shared::{
        NameLimits, PromiseConfig, PromiseStoreError,
    };

    use crate::native::PostgresStore;
    use crate::stores::durable_promises::postgres::PostgresPromiseStore;

    /// Returns the default [`NameLimits`] for PostgreSQL storage.
    #[must_use]
    pub const fn default_name_limits() -> NameLimits {
        NameLimits {
            max_name_bytes: 1_024,
            max_segment_bytes: 128,
            max_nesting_depth: 32,
        }
    }

    /// Builds a [`PostgresPromiseStore`] backed by [`PostgresStore`] with default PostgreSQL [`NameLimits`].
    ///
    /// # Errors
    ///
    /// Returns [`PromiseStoreError::InvalidNameLimits`] if the limits fail validation.
    pub fn new_postgres_promise_store(
        query_store: Arc<PostgresStore>,
        ctx: Ctx,
        verifier: Arc<dyn SignatureVerifier>,
        config: PromiseConfig,
    ) -> Result<PostgresPromiseStore<PostgresStore>, PromiseStoreError> {
        PostgresPromiseStore::with_name_limits(
            query_store,
            ctx,
            verifier,
            config,
            default_name_limits(),
        )
    }
}

#[cfg(all(not(target_arch = "wasm32"), feature = "postgres"))]
pub use binding::{default_name_limits, new_postgres_promise_store};
