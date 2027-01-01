//! Consolidated Secrets Durable Object (DO) scope and binding metadata.

use serde::{Deserialize, Serialize};

/// Scope identifying a secrets vault inside a Cloudflare Durable Object.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SecretsScope {
    /// Cloudflare account identifier.
    pub account_id: String,
    /// Logical vault name.
    pub vault_name: String,
}

impl SecretsScope {
    /// Create a new [`SecretsScope`].
    #[must_use]
    pub fn new(account_id: impl Into<String>, vault_name: impl Into<String>) -> Self {
        Self {
            account_id: account_id.into(),
            vault_name: vault_name.into(),
        }
    }

    /// Return a deterministic Durable Object name key for this scope.
    #[must_use]
    pub fn object_name(&self) -> String {
        format!("secrets:{}:{}", self.account_id, self.vault_name)
    }
}
