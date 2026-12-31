//! Key-value backed pending sign-in store for upstream social login flows.
//!
//! Stores pending upstream OAuth and `OpenID` Connect (OIDC) state inside the
//! configured [`KeyValueStore`] instead of process-local memory. This lets
//! callbacks succeed across isolate evictions and prevents replay through
//! atomic [`KeyValueStore::take`].

use foundation_context::Ctx;
use foundation_db::KeyValueStore;
use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::shared::auth_session::{AuthSessionError, UpstreamAuthSession};

/// Prefix for pending social sign-in entries in the shared cache.
pub const PENDING_SIGN_IN_PREFIX: &str = "social:pending:";

#[derive(Debug, Clone, Serialize, Deserialize)]
struct StoredPendingSignIn {
    session: UpstreamAuthSession,
    /// Expiration timestamp in Unix epoch milliseconds for cache sweeping.
    expires_at: i64,
}

fn entry_key(state: &str) -> String {
    format!("{PENDING_SIGN_IN_PREFIX}{state}")
}

/// Persistent single-use store for pending social login state.
#[derive(Clone)]
pub struct PendingSignInStore<KV: KeyValueStore> {
    cache: KV,
}

impl<KV: KeyValueStore> PendingSignInStore<KV> {
    /// Wrap a [`KeyValueStore`] backend.
    #[must_use]
    pub fn new(cache: KV) -> Self {
        Self { cache }
    }

    /// Persist a pending sign-in session keyed by `session.state`.
    ///
    /// # Errors
    ///
    /// Returns [`AuthSessionError::Storage`] when the cache write fails.
    #[tracing::instrument(skip_all)]
    pub async fn insert(&self, session: &UpstreamAuthSession) -> Result<(), AuthSessionError> {
        let expires_at_u64 = session
            .created_at
            .saturating_add(session.ttl_seconds.saturating_mul(1000));
        let expires_at = i64::try_from(expires_at_u64).unwrap_or(i64::MAX);
        let stored = StoredPendingSignIn {
            session: session.clone(),
            expires_at,
        };
        self.cache
            .set(&entry_key(&session.state), stored)
            .await
            .map_err(|e| AuthSessionError::Storage(e.to_string()))?;
        debug!("stored pending social sign-in session");
        Ok(())
    }

    /// Atomically consume a pending sign-in session and check its expiry.
    ///
    /// # Errors
    ///
    /// Returns [`AuthSessionError::NotFound`] if missing,
    /// [`AuthSessionError::AlreadyConsumed`] if marked consumed,
    /// [`AuthSessionError::Expired`] if past TTL on `ctx`, or
    /// [`AuthSessionError::Storage`] on cache failure.
    #[tracing::instrument(skip_all)]
    pub async fn take(
        &self,
        state: &str,
        ctx: &Ctx,
    ) -> Result<UpstreamAuthSession, AuthSessionError> {
        let stored = self
            .cache
            .take::<StoredPendingSignIn>(&entry_key(state))
            .await
            .map_err(|e| AuthSessionError::Storage(e.to_string()))?
            .ok_or(AuthSessionError::NotFound)?;
        let session = stored.session;
        if session.consumed {
            return Err(AuthSessionError::AlreadyConsumed);
        }
        if session.is_expired(ctx) {
            return Err(AuthSessionError::Expired);
        }
        Ok(session)
    }

    /// Delete a pending sign-in entry without returning it.
    ///
    /// # Errors
    ///
    /// Returns [`AuthSessionError::Storage`] when the cache delete fails.
    pub async fn delete(&self, state: &str) -> Result<(), AuthSessionError> {
        self.cache
            .delete(&entry_key(state))
            .await
            .map_err(|e| AuthSessionError::Storage(e.to_string()))
    }
}
