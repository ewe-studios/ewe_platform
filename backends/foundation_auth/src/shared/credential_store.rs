//! Credential storage wrapping `foundation_db::StorageProvider`.
//!
//! `foundation_db` already selects the backend (Turso, libsql, D1, R2, JSON
//! file, in-memory) through `StorageBackend`. There is no reason to expose
//! one credential-store wrapper per backend: a single [`CredentialStorage`]
//! covers every backend `foundation_db` supports.
//!
//! `StorageProvider` implements only the async storage traits, and
//! [`CredentialStore`] — the only credential trait — maps onto them
//! directly. Its futures are `Send` natively (so they run on valtron's thread
//! pool) and `?Send` on wasm, where the D1 bindings hold JS values.

use std::sync::Arc;

use foundation_context::Ctx;
#[cfg(all(feature = "turso", not(target_family = "wasm")))]
use foundation_db::StorageBackend;
use foundation_db::{core::KeyValueStore, StorageError, StorageProvider};
use serde::{Deserialize, Serialize};

use crate::shared::clock::now_seconds;
use crate::shared::oauth_token::OAuthToken;

/// Credential storage API.
///
/// Implementations use native async/await for I/O (e.g. D1 Promises,
/// HTTP requests). Specific impls exist for each storage type to avoid
/// orphan/coherence conflicts. The futures are `Send` natively and `?Send` on
/// wasm.
#[cfg_attr(target_family = "wasm", async_trait::async_trait(?Send))]
#[cfg_attr(not(target_family = "wasm"), async_trait::async_trait)]
pub trait CredentialStore: Sync {
    /// Get a credential by key.
    async fn get<V: for<'de> Deserialize<'de> + Send + 'static>(
        &self,
        key: &str,
    ) -> Result<Option<V>, CredentialStoreError>;

    /// Set a credential.
    async fn set<V: Serialize + Send + 'static>(
        &self,
        key: &str,
        value: V,
    ) -> Result<(), CredentialStoreError>;

    /// Delete a credential.
    async fn delete(&self, key: &str) -> Result<(), CredentialStoreError>;

    /// Check whether a credential exists.
    async fn exists(&self, key: &str) -> Result<bool, CredentialStoreError>;

    /// List credential keys, optionally filtered by prefix.
    async fn list_keys(&self, prefix: Option<&str>) -> Result<Vec<String>, CredentialStoreError>;
}

/// Credential store error type.
#[derive(derive_more::From, Debug)]
pub enum CredentialStoreError {
    /// Storage backend error.
    Storage(StorageError),
    /// Serialization error.
    #[from(ignore)]
    Serialization(String),
    /// Credential not found.
    #[from(ignore)]
    NotFound(String),
    /// Generic error.
    #[from(ignore)]
    Generic(String),
}

impl core::fmt::Display for CredentialStoreError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            CredentialStoreError::Storage(e) => write!(f, "Storage error: {e}"),
            CredentialStoreError::Serialization(s) => write!(f, "Serialization error: {s}"),
            CredentialStoreError::NotFound(s) => write!(f, "Credential not found: {s}"),
            CredentialStoreError::Generic(s) => write!(f, "Credential store error: {s}"),
        }
    }
}

impl std::error::Error for CredentialStoreError {}

/// Credential storage backed by a [`foundation_db::StorageProvider`].
///
/// The backend (Turso, libsql, D1, R2, JSON file, in-memory) is chosen when
/// the underlying [`StorageProvider`] is constructed. This type adapts it to
/// [`CredentialStore`].
pub struct CredentialStorage {
    storage: Arc<StorageProvider>,
}

impl CredentialStorage {
    /// Wrap an existing [`StorageProvider`].
    #[must_use]
    pub fn new(storage: StorageProvider) -> Self {
        Self {
            storage: Arc::new(storage),
        }
    }

    /// Build credential storage against a Turso database URL.
    ///
    /// # Errors
    ///
    /// Returns [`CredentialStoreError`] if the Turso backend cannot be
    /// initialized.
    #[cfg(all(feature = "turso", not(target_family = "wasm")))]
    pub async fn turso(
        url: &str,
        ctx: foundation_context::Ctx,
    ) -> Result<Self, CredentialStoreError> {
        let storage = StorageProvider::new(StorageBackend::Turso {
            url: url.to_string(),
            ctx: ctx.into(),
        })
        .await?;
        Ok(Self::new(storage))
    }

    /// Build in-memory credential storage. Intended for tests and local
    /// development.
    #[must_use]
    pub fn memory() -> Self {
        Self::new(StorageProvider::memory())
    }

    /// Borrow the underlying [`StorageProvider`].
    #[must_use]
    pub fn provider(&self) -> &StorageProvider {
        &self.storage
    }
}

/// Credential storage over any [`foundation_db::KeyValueStore`]: the `IdP`
/// keeps sessions in the same store it uses for its other short-lived state.
pub struct KvCredentialStore<KV> {
    kv: KV,
}

impl<KV> KvCredentialStore<KV> {
    /// Wrap a key-value store.
    #[must_use]
    pub fn new(kv: KV) -> Self {
        Self { kv }
    }
}

#[cfg_attr(target_family = "wasm", async_trait::async_trait(?Send))]
#[cfg_attr(not(target_family = "wasm"), async_trait::async_trait)]
impl<KV: foundation_db::KeyValueStore> CredentialStore for KvCredentialStore<KV> {
    async fn get<V: for<'de> Deserialize<'de> + Send + 'static>(
        &self,
        key: &str,
    ) -> Result<Option<V>, CredentialStoreError> {
        self.kv
            .get(key)
            .await
            .map_err(CredentialStoreError::Storage)
    }

    async fn set<V: Serialize + Send + 'static>(
        &self,
        key: &str,
        value: V,
    ) -> Result<(), CredentialStoreError> {
        self.kv
            .set(key, value)
            .await
            .map_err(CredentialStoreError::Storage)
    }

    async fn delete(&self, key: &str) -> Result<(), CredentialStoreError> {
        self.kv
            .delete(key)
            .await
            .map_err(CredentialStoreError::Storage)
    }

    async fn exists(&self, key: &str) -> Result<bool, CredentialStoreError> {
        self.kv
            .exists(key)
            .await
            .map_err(CredentialStoreError::Storage)
    }

    async fn list_keys(&self, prefix: Option<&str>) -> Result<Vec<String>, CredentialStoreError> {
        self.kv
            .list_keys(prefix)
            .await
            .map_err(CredentialStoreError::Storage)?
            .collect_all()
            .await
            .map_err(CredentialStoreError::Storage)
    }
}

#[cfg_attr(target_family = "wasm", async_trait::async_trait(?Send))]
#[cfg_attr(not(target_family = "wasm"), async_trait::async_trait)]
impl CredentialStore for CredentialStorage {
    async fn get<V: for<'de> Deserialize<'de> + Send + 'static>(
        &self,
        key: &str,
    ) -> Result<Option<V>, CredentialStoreError> {
        KeyValueStore::get(self.storage.as_ref(), key)
            .await
            .map_err(|e| match e {
                StorageError::NotFound(_) => CredentialStoreError::NotFound(key.to_string()),
                other => CredentialStoreError::Storage(other),
            })
    }

    async fn set<V: Serialize + Send + 'static>(
        &self,
        key: &str,
        value: V,
    ) -> Result<(), CredentialStoreError> {
        KeyValueStore::set(self.storage.as_ref(), key, value)
            .await
            .map_err(CredentialStoreError::Storage)
    }

    async fn delete(&self, key: &str) -> Result<(), CredentialStoreError> {
        KeyValueStore::delete(self.storage.as_ref(), key)
            .await
            .map_err(CredentialStoreError::Storage)
    }

    async fn exists(&self, key: &str) -> Result<bool, CredentialStoreError> {
        KeyValueStore::exists(self.storage.as_ref(), key)
            .await
            .map_err(CredentialStoreError::Storage)
    }

    async fn list_keys(&self, prefix: Option<&str>) -> Result<Vec<String>, CredentialStoreError> {
        KeyValueStore::list_keys(self.storage.as_ref(), prefix)
            .await
            .map_err(CredentialStoreError::Storage)?
            .collect_all()
            .await
            .map_err(CredentialStoreError::Storage)
    }
}

/// Helper methods for OAuth token storage.
#[cfg_attr(target_family = "wasm", async_trait::async_trait(?Send))]
#[cfg_attr(not(target_family = "wasm"), async_trait::async_trait)]
pub trait OAuthTokenStore: CredentialStore {
    /// Store OAuth tokens for a provider.
    ///
    /// # Errors
    ///
    /// Returns [`CredentialStoreError`] if the storage operation fails.
    async fn store_oauth_token(
        &self,
        provider: &str,
        token: &OAuthToken,
    ) -> Result<(), CredentialStoreError> {
        let key = format!("oauth:token:{provider}");
        self.set(&key, token.clone()).await
    }

    /// Get OAuth tokens for a provider.
    ///
    /// # Errors
    ///
    /// Returns [`CredentialStoreError`] if the storage operation or
    /// deserialization fails.
    async fn get_oauth_token(
        &self,
        provider: &str,
    ) -> Result<Option<OAuthToken>, CredentialStoreError> {
        let key = format!("oauth:token:{provider}");
        self.get(&key).await
    }

    /// Delete OAuth tokens for a provider.
    ///
    /// # Errors
    ///
    /// Returns [`CredentialStoreError`] if the storage operation fails.
    async fn delete_oauth_token(&self, provider: &str) -> Result<(), CredentialStoreError> {
        let key = format!("oauth:token:{provider}");
        self.delete(&key).await
    }

    /// Store OAuth state (for PKCE flow).
    ///
    /// # Errors
    ///
    /// Returns [`CredentialStoreError`] if the storage operation fails.
    async fn store_oauth_state(
        &self,
        state: &str,
        code_verifier: &str,
        expires_at: i64,
    ) -> Result<(), CredentialStoreError> {
        let key = format!("oauth:state:{state}");
        let value = OAuthState {
            code_verifier: code_verifier.to_string(),
            expires_at,
        };
        self.set(&key, value).await
    }

    /// Get and validate OAuth state.
    ///
    /// # Errors
    ///
    /// Returns [`CredentialStoreError`] if the storage operation or
    /// deserialization fails.
    async fn get_oauth_state(
        &self,
        state: &str,
    ) -> Result<Option<OAuthState>, CredentialStoreError> {
        let key = format!("oauth:state:{state}");
        self.get(&key).await
    }

    /// Delete OAuth state.
    ///
    /// # Errors
    ///
    /// Returns [`CredentialStoreError`] if the storage operation fails.
    async fn delete_oauth_state(&self, state: &str) -> Result<(), CredentialStoreError> {
        let key = format!("oauth:state:{state}");
        self.delete(&key).await
    }
}

/// OAuth state for PKCE flow.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OAuthState {
    /// The PKCE code verifier.
    pub code_verifier: String,
    /// When the state expires (Unix timestamp).
    pub expires_at: i64,
}

impl OAuthState {
    /// Check if the state is expired.
    #[must_use]
    pub fn is_expired(&self, ctx: &Ctx) -> bool {
        now_seconds(ctx) >= self.expires_at
    }
}

// Blanket impl: any credential store picks up the OAuth helpers for free.
impl<T: CredentialStore + ?Sized> OAuthTokenStore for T {}

/// Credential wrapper for secure storage.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoredCredential<T> {
    /// The credential data.
    pub data: T,
    /// When the credential was created.
    pub created_at: i64,
    /// When the credential was last accessed.
    pub last_accessed_at: Option<i64>,
    /// Metadata (encrypted if sensitive).
    pub metadata: Option<serde_json::Value>,
}

impl<T> StoredCredential<T> {
    /// Create a new stored credential.
    #[must_use]
    pub fn new(data: T, ctx: &Ctx) -> Self {
        Self {
            data,
            created_at: now_seconds(ctx),
            last_accessed_at: None,
            metadata: None,
        }
    }

    /// Mark the credential as accessed.
    pub fn mark_accessed(&mut self, ctx: &Ctx) {
        self.last_accessed_at = Some(now_seconds(ctx));
    }
}
