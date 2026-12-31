//! External boundary stubs for multi-tenancy executable specifications.
//!
//! Only external boundaries outside the system under test are stubbed:
//! - [`IdentityProviderStub`] stubs Google `OpenID` Connect (OIDC) code verification.
//! - [`EmailStub`] wraps [`foundation_email::MemoryEmailSender`] to inspect sent messages.
//! - [`UnavailableQueryStore`] simulates an unreachable primary database for fail-closed tests.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use foundation_auth::accept_company_invitation::{GoogleIdentity, IdentityProvider};
use foundation_db::core::errors::{StorageError, StorageResult};
use foundation_db::core::storage_provider::{AsyncQueryStream, DataValue, QueryStore};
use foundation_email::{MemoryEmailSender, SentEmail};

/// Stub for the external Google `OpenID` Connect (OIDC) identity provider.
#[derive(Clone, Default)]
pub struct IdentityProviderStub {
    codes: Arc<Mutex<HashMap<String, GoogleIdentity>>>,
}

impl IdentityProviderStub {
    /// Create an empty identity provider stub.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Register an authorization code that resolves to `identity`.
    pub fn register(&self, code: &str, subject: &str, email: &str) {
        let mut guard = self.codes.lock().expect("lock identity stub");
        guard.insert(
            code.to_string(),
            GoogleIdentity {
                subject: subject.to_string(),
                email: email.to_string(),
            },
        );
    }
}

#[async_trait::async_trait]
impl IdentityProvider for IdentityProviderStub {
    async fn verify(&self, code: &str) -> Option<GoogleIdentity> {
        let guard = self.codes.lock().expect("lock identity stub");
        guard.get(code).cloned()
    }
}

/// Wrapper around [`MemoryEmailSender`] that extracts tokens and mailbox proofs from sent mail.
#[derive(Clone, Default)]
pub struct EmailStub {
    inner: Arc<MemoryEmailSender>,
}

impl EmailStub {
    /// Create a new email stub backed by [`MemoryEmailSender`].
    #[must_use]
    pub fn new() -> Self {
        Self {
            inner: Arc::new(MemoryEmailSender::new()),
        }
    }

    /// Return the underlying [`MemoryEmailSender`] as a trait object.
    #[must_use]
    pub fn sender(&self) -> Arc<dyn foundation_email::EmailSender> {
        Arc::clone(&self.inner) as Arc<dyn foundation_email::EmailSender>
    }

    /// Return every email recorded so far.
    #[must_use]
    pub fn sent(&self) -> Vec<SentEmail> {
        self.inner.sent()
    }

    /// Extract the platform setup token from the most recent sent email.
    #[must_use]
    pub fn last_setup_token(&self) -> Option<String> {
        let mail = self.inner.last()?;
        let body = mail.message.text.as_deref()?;
        for line in body.lines() {
            if let Some(token) = line.strip_prefix("Platform setup verification token: ") {
                return Some(token.trim().to_string());
            }
        }
        None
    }

    /// Extract the mailbox proof from the most recent invitation email.
    #[must_use]
    pub fn last_invitation_proof(&self) -> Option<String> {
        let mail = self.inner.last()?;
        let body = mail.message.text.as_deref()?;
        for line in body.lines() {
            if let Some(proof) = line.strip_prefix("Mailbox proof: ") {
                return Some(proof.trim().to_string());
            }
        }
        None
    }
}

/// Failing [`QueryStore`] used to prove fail-closed ownership behavior when storage is unreachable.
pub struct UnavailableQueryStore;

#[async_trait::async_trait]
impl QueryStore for UnavailableQueryStore {
    async fn query(&self, _sql: &str, _params: &[DataValue]) -> StorageResult<AsyncQueryStream> {
        Err(StorageError::Backend("primary database unreachable".into()))
    }

    async fn execute(&self, _sql: &str, _params: &[DataValue]) -> StorageResult<u64> {
        Err(StorageError::Backend("primary database unreachable".into()))
    }

    async fn execute_batch(&self, _sql: &str) -> StorageResult<()> {
        Err(StorageError::Backend("primary database unreachable".into()))
    }
}
