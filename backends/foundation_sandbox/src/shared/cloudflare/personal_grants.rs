//! Keep one authoritative grant set for each Access policy and apply it to the provider.

use std::collections::BTreeSet;
use std::sync::Arc;

use foundation_db::core::storage_provider::{
    content_etag, BlobPutCondition, BlobStore, StorageError,
};
use futures::lock::Mutex;
use serde::{Deserialize, Serialize};

use crate::shared::personal_host::{valid_email, PersonalHostKey};

/// The one durable key that holds the authoritative grant set of this policy.
///
/// A separate Durable Object owns this key. Administrators write this set
/// before they change the provider policy. A retry and a restart reconcile the
/// complete set, so one administrator cannot discard another one's grant.
const GRANT_SET_KEY: &str = "grants";

/// A grant failure with no credential or provider response body.
#[derive(Debug, Eq, PartialEq, derive_more::Display, derive_more::Error)]
pub enum GrantError {
    /// Only the authenticated owner can invite another user.
    #[display("the signed-in user cannot administer this personal Worker")]
    Forbidden,
    /// The caller supplied an invalid exact email.
    #[display("supply one exact email address")]
    InvalidEmail,
    /// A concurrent policy change raced this grant. Read the policy and retry.
    #[display("a concurrent Access policy change raced this grant; retry the grant")]
    Conflict,
    /// The provider rejected the policy update or its readback.
    #[display("the Access policy update or verification failed; retry the grant")]
    Provider,
    /// The authoritative or verified permission record could not be persisted.
    #[display("the Worker could not persist its grant state; retry the grant")]
    Storage,
}

/// Apply one authoritative email set to the bound Access policy.
#[allow(async_fn_in_trait)]
pub trait GrantPolicy {
    /// Add every email that the policy lacks. Keep every other restriction.
    ///
    /// The provider readback must contain every email and every original
    /// restriction before the call succeeds.
    ///
    /// # Errors
    /// Returns [`GrantError::Conflict`] when a concurrent policy change raced
    /// the update, and another error when the provider refuses the operation.
    async fn ensure_emails(&self, emails: &[String]) -> Result<(), GrantError>;
}

/// The durable grant set of one policy.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
struct GrantSet {
    /// Every exact email that an owner requested, in stable sorted order.
    emails: BTreeSet<String>,
}

/// One active instance per policy. Durable storage belongs to that same policy.
pub struct GrantCoordinator {
    storage: Arc<dyn BlobStore>,
    serial: Mutex<()>,
    max_attempts: usize,
}

impl GrantCoordinator {
    /// Construct the coordinator with the policy's persistent storage.
    ///
    /// `max_attempts` bounds the conditional-write and reconcile attempts.
    /// Take it from the platform limits.
    #[must_use]
    pub fn new(storage: Arc<dyn BlobStore>, max_attempts: usize) -> Self {
        Self {
            storage,
            serial: Mutex::new(()),
            max_attempts: max_attempts.max(1),
        }
    }

    /// Authorize the signed identity, record the grant, and apply the full set.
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
        self.request(&email).await?;
        self.reconcile(policy).await
    }

    /// Add one email to the durable authoritative set with a conditional write.
    async fn request(&self, email: &str) -> Result<(), GrantError> {
        for _ in 0..self.max_attempts {
            let current = self.read_set().await?;
            if current
                .as_ref()
                .is_some_and(|(_, set)| set.emails.contains(email))
            {
                return Ok(());
            }
            let mut set = match &current {
                Some((_, set)) => GrantSet::clone(set),
                None => GrantSet::default(),
            };
            set.emails.insert(email.to_owned());
            let bytes = serde_json::to_vec(&set).map_err(|_| GrantError::Storage)?;
            let condition = match &current {
                Some((stored, _)) => BlobPutCondition::IfMatch(content_etag(stored)),
                None => BlobPutCondition::IfNoneMatch,
            };
            match self
                .storage
                .put_blob_conditionally(GRANT_SET_KEY, &bytes, condition)
                .await
            {
                Ok(()) => return Ok(()),
                Err(StorageError::PreconditionFailed(_)) => continue,
                Err(_) => return Err(GrantError::Storage),
            }
        }
        Err(GrantError::Conflict)
    }

    /// Apply the durable set until the provider shows it and the set is stable.
    async fn reconcile<P: GrantPolicy>(&self, policy: &P) -> Result<(), GrantError> {
        for _ in 0..self.max_attempts {
            let (_, before) = self.read_set().await?.ok_or(GrantError::Storage)?;
            let emails: Vec<String> = before.emails.iter().cloned().collect();
            match policy.ensure_emails(&emails).await {
                Ok(()) => {}
                Err(GrantError::Conflict) => continue,
                Err(error) => return Err(error),
            }
            let (_, after) = self.read_set().await?.ok_or(GrantError::Storage)?;
            if after.emails == before.emails {
                return Ok(());
            }
        }
        Err(GrantError::Conflict)
    }

    async fn read_set(&self) -> Result<Option<(Vec<u8>, GrantSet)>, GrantError> {
        let Some(bytes) = self
            .storage
            .get_blob(GRANT_SET_KEY)
            .await
            .map_err(|_| GrantError::Storage)?
        else {
            return Ok(None);
        };
        let set: GrantSet = serde_json::from_slice(&bytes).map_err(|_| GrantError::Storage)?;
        if !set.emails.iter().all(|email| valid_email(email)) {
            return Err(GrantError::Storage);
        }
        Ok(Some((bytes, set)))
    }
}
