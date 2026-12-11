//! Persist and serialize the read, update, and verification of one Access policy.

use std::sync::Arc;

use foundation_db::core::storage_provider::BlobStore;
use futures::lock::Mutex;
use sha2::{Digest, Sha256};

use crate::shared::personal_host::{valid_email, PersonalHostKey};

/// A grant failure with no credential or provider response body.
#[derive(Debug, Eq, PartialEq, derive_more::Display, derive_more::Error)]
pub enum GrantError {
    /// Only the authenticated owner can invite another user.
    #[display("the signed-in user cannot administer this personal Worker")]
    Forbidden,
    /// The caller supplied an invalid exact email.
    #[display("supply one exact email address")]
    InvalidEmail,
    /// The provider rejected the policy update or its readback.
    #[display("the Access policy update or verification failed; retry the grant")]
    Provider,
    /// The pending or verified permission record could not be persisted.
    #[display("the Worker could not persist its grant state; retry the grant")]
    Storage,
}

/// Update the bound Access policy and verify the resulting restrictions and allowed email.
#[allow(async_fn_in_trait)]
pub trait GrantPolicy {
    /// Add this email idempotently. Verify the full provider readback before returning success.
    ///
    /// # Errors
    /// Returns an error when provider read, update, or verification fails.
    async fn ensure_email(&self, email: &str) -> Result<(), GrantError>;
}

/// One active instance per policy. Durable storage belongs to that same policy.
pub struct GrantCoordinator {
    storage: Arc<dyn BlobStore>,
    serial: Mutex<()>,
}

impl GrantCoordinator {
    /// Construct the coordinator with the policy's persistent storage.
    #[must_use]
    pub fn new(storage: Arc<dyn BlobStore>) -> Self {
        Self {
            storage,
            serial: Mutex::new(()),
        }
    }

    /// Authorize the signed identity, reconcile an interrupted grant, and apply this grant.
    ///
    /// # Errors
    /// Returns an error when authorization, input validation, persistence, or provider verification fails.
    pub async fn grant<P: GrantPolicy>(
        &self,
        host: &PersonalHostKey,
        signed_in: &str,
        email: &str,
        policy: &P,
    ) -> Result<(), GrantError> {
        if !host.owner().eq_ignore_ascii_case(signed_in) {
            return Err(GrantError::Forbidden);
        }
        if !valid_email(email) {
            return Err(GrantError::InvalidEmail);
        }
        let email = email.to_ascii_lowercase();
        let _guard = self.serial.lock().await;
        if let Some(pending) = self
            .storage
            .get_blob("pending")
            .await
            .map_err(|_| GrantError::Storage)?
        {
            let pending = std::str::from_utf8(&pending).map_err(|_| GrantError::Storage)?;
            if !valid_email(pending) {
                return Err(GrantError::Storage);
            }
            self.complete(pending, policy).await?;
            if pending == email {
                return Ok(());
            }
        }
        self.storage
            .put_blob("pending", email.as_bytes())
            .await
            .map_err(|_| GrantError::Storage)?;
        self.complete(&email, policy).await
    }

    async fn complete<P: GrantPolicy>(&self, email: &str, policy: &P) -> Result<(), GrantError> {
        policy.ensure_email(email).await?;
        let key = format!("grants/{:x}", Sha256::digest(email.as_bytes()));
        self.storage
            .put_blob(&key, email.as_bytes())
            .await
            .map_err(|_| GrantError::Storage)?;
        self.storage
            .delete_blob("pending")
            .await
            .map_err(|_| GrantError::Storage)
    }
}
