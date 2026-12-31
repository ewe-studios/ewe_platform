//! Pure-Rust Web Authentication (`WebAuthn`) and FIDO2 passkey service.
//!
//! WHY: Passkey registration and authentication must work identically on native
//! and WebAssembly (`wasm32-unknown-unknown`) hosts with zero OpenSSL
//! dependency.
//!
//! WHAT: Provides [`WebAuthnService`] and its request and response data
//! transfer objects (DTOs) backed by [`crate::shared::webauthn`].
//!
//! HOW: Ceremony state is serialized into the shared `KeyValueStore` cache and
//! consumed atomically on finish. Identifiers and challenges come from the
//! injected `foundation_context::Ctx` entropy source.

use std::sync::Arc;

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine as _;
use foundation_context::Ctx;
use foundation_db::{AuthStore, KeyValueStore, StoredPasskey};
use futures_lite::StreamExt;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tracing::{debug, info, instrument, warn};

use crate::shared::clock::now_millis;
use crate::shared::webauthn::{
    finish_authentication, finish_registration, start_authentication, start_registration,
    AuthenticationAuthenticatorResponse, AuthenticationResponse, PendingAuthentication,
    PendingRegistration, RegistrationAuthenticatorResponse, RegistrationResponse, StoredCredential,
    WebAuthnConfig, WebAuthnUser,
};

use super::super::config::IdpConfig;
use super::super::models::Passkey;
use super::super::storage::StorageOpError;

// ─── Public request and response types ───────────────────────────────────────

/// Browser registration options and server ceremony session identifier.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebAuthnRegistrationOptions {
    #[serde(rename = "publicKey")]
    pub public_key: serde_json::Value,
    pub session: String,
}

/// Browser authentication options and server ceremony session identifier.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebAuthnAuthOptions {
    #[serde(rename = "publicKey")]
    pub public_key: serde_json::Value,
    pub session: String,
}

/// Request payload to complete a passkey registration ceremony.
#[derive(Debug, Deserialize)]
pub struct WebAuthnRegisterFinishRequest {
    pub session: Option<String>,
    pub id: Option<String>,
    pub response: Option<serde_json::Value>,
    pub name: Option<String>,
}

/// Request payload to complete a `WebAuthn` authentication ceremony.
#[derive(Debug, Deserialize)]
pub struct WebAuthnAuthFinishRequest {
    pub session: Option<String>,
    pub id: Option<String>,
    pub response: Option<serde_json::Value>,
}

/// Request payload to start passkey-only login by email address.
#[derive(Debug, Deserialize)]
pub struct PasskeyLoginStartRequest {
    pub email: Option<String>,
}

/// Request payload to complete passkey-only login.
#[derive(Debug, Deserialize)]
pub struct PasskeyLoginFinishRequest {
    pub session: Option<String>,
    pub id: Option<String>,
    pub response: Option<serde_json::Value>,
}

// ─── Ceremony state stored in the shared key-value cache ─────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
struct RegState {
    user_id: String,
    pending: PendingRegistration,
    expires_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct AuthState {
    user_id: String,
    pending: PendingAuthentication,
    expires_at: i64,
}

fn reg_key(session: &str) -> String {
    format!("wa:reg:{session}")
}

fn auth_key(session: &str) -> String {
    format!("wa:auth:{session}")
}

// ─── Service ──────────────────────────────────────────────────────────────────

/// Web Authentication (`WebAuthn`) service for passkey registration and login.
///
/// Ceremony state lives in the shared `KeyValueStore` cache so different
/// handler instances or nodes can serve the start and finish steps. Each cache
/// entry is consumed atomically on finish to prevent replay.
pub struct WebAuthnService<S: AuthStore + Send + Sync, KV: KeyValueStore> {
    store: Arc<S>,
    cache: KV,
    config: WebAuthnConfig,
    ctx: Ctx,
}

impl<S: AuthStore + Send + Sync, KV: KeyValueStore> WebAuthnService<S, KV> {
    /// Build the service from the identity provider configuration.
    ///
    /// Uses the issuer domain as the relying party identifier (RP ID) and the
    /// normalized issuer origin plus any configured `allowed_origins` as
    /// expected origins.
    ///
    /// # Panics
    ///
    /// Panics if `config.issuer_url` is not a valid Uniform Resource Locator
    /// (URL) or has no domain name.
    // Preserves the public constructor signature shared with other services.
    #[allow(clippy::needless_pass_by_value)]
    #[must_use]
    pub fn new(config: Arc<IdpConfig>, store: Arc<S>, cache: KV, ctx: Ctx) -> Self {
        let parsed_origin =
            url::Url::parse(&config.issuer_url).expect("Invalid issuer URL for WebAuthn origin");
        let rp_id = parsed_origin
            .domain()
            .expect("The WebAuthn issuer must have a domain name")
            .to_string();
        let mut expected_origins = vec![parsed_origin.origin().ascii_serialization()];
        for origin in &config.allowed_origins {
            if !expected_origins.iter().any(|existing| existing == origin) {
                expected_origins.push(origin.clone());
            }
        }
        let webauthn_config =
            WebAuthnConfig::new(rp_id.clone(), rp_id).with_origins(expected_origins);
        Self {
            store,
            cache,
            config: webauthn_config,
            ctx,
        }
    }

    /// Generate a deterministic hex identifier from the injected context
    /// entropy source.
    fn next_entropy_hex(&self, byte_len: usize) -> Result<String, StorageOpError> {
        let env = self
            .ctx
            .require_env()
            .map_err(|e| StorageOpError::Query(format!("effect environment: {e}")))?;
        let mut bytes = vec![0u8; byte_len];
        env.entropy()
            .fill(&mut bytes)
            .map_err(|e| StorageOpError::Query(format!("entropy fill: {e}")))?;
        Ok(hex::encode(bytes))
    }

    /// Start passkey registration for `user_id` and `email`.
    ///
    /// # Errors
    ///
    /// Returns [`StorageOpError`] if challenge generation or cache storage
    /// fails.
    #[instrument(skip_all, fields(rp_id = %self.config.rp_id))]
    pub async fn register_start(
        &self,
        user_id: &str,
        email: &str,
    ) -> Result<WebAuthnRegistrationOptions, StorageOpError> {
        let existing = self.collect_passkeys(user_id).await?;
        let exclude_ids: Vec<Vec<u8>> = existing.into_iter().map(|pk| pk.credential_id).collect();
        let user_handle = stable_user_handle(user_id);
        let user = WebAuthnUser {
            id: user_handle,
            name: email.to_string(),
            display_name: email.to_string(),
        };

        let (options, pending) =
            start_registration(&self.config, &user, &exclude_ids, &self.ctx)
                .map_err(|e| StorageOpError::Query(format!("WebAuthn register start: {e}")))?;

        let session = self.next_entropy_hex(24)?;
        let expires_at = pending.expires_at_ms;
        self.cache
            .set(
                &reg_key(&session),
                RegState {
                    user_id: user_id.to_string(),
                    pending,
                    expires_at,
                },
            )
            .await
            .map_err(|e| StorageOpError::Query(format!("cache set: {e}")))?;

        let public_key = serde_json::to_value(&options)
            .map_err(|e| StorageOpError::Parse(format!("serialize options: {e}")))?;

        debug!(
            exclude_count = exclude_ids.len(),
            "stored WebAuthn registration ceremony"
        );
        Ok(WebAuthnRegistrationOptions {
            public_key,
            session,
        })
    }

    /// Verify a registration response and persist the new passkey.
    ///
    /// # Errors
    ///
    /// Returns [`StorageOpError`] if the session is missing or expired,
    /// verification fails, or storage fails.
    #[instrument(skip_all, fields(rp_id = %self.config.rp_id))]
    pub async fn register_finish(
        &self,
        req: &WebAuthnRegisterFinishRequest,
    ) -> Result<Passkey, StorageOpError> {
        let session_id = req
            .session
            .as_deref()
            .ok_or_else(|| StorageOpError::Query("Missing session".into()))?;

        let state: RegState = self
            .cache
            .take(&reg_key(session_id))
            .await
            .map_err(|e| StorageOpError::Query(format!("cache take: {e}")))?
            .ok_or_else(|| StorageOpError::Query("Invalid or expired session".into()))?;

        let response = parse_registration_response(req)?;
        let registered = finish_registration(&self.config, &state.pending, &response, &self.ctx)
            .map_err(|e| {
                warn!(error = %e, "WebAuthn registration verification failed");
                StorageOpError::Query(format!("Verify registration: {e}"))
            })?;

        let stored_cred = StoredCredential::from(&registered);
        let stored_cbor = serde_cbor::to_vec(&stored_cred)
            .map_err(|e| StorageOpError::Parse(format!("Serialize passkey: {e}")))?;

        let passkey_id = self.next_entropy_hex(16)?;
        let our_passkey = Passkey {
            id: passkey_id,
            user_id: state.user_id,
            name: req.name.clone().unwrap_or_else(|| "Passkey".into()),
            credential_id: registered.credential_id,
            credential_public_key: stored_cbor,
            counter: registered.sign_count,
            created_at: now_millis(&self.ctx),
            last_used_at: None,
        };

        let stored = StoredPasskey {
            id: our_passkey.id.clone(),
            user_id: our_passkey.user_id.clone(),
            name: our_passkey.name.clone(),
            credential_id: our_passkey.credential_id.clone(),
            credential_public_key: our_passkey.credential_public_key.clone(),
            counter: our_passkey.counter,
            created_at: our_passkey.created_at,
            last_used_at: our_passkey.last_used_at,
        };
        self.store
            .as_ref()
            .store_passkey(&stored)
            .await
            .map_err(StorageOpError::Query)?;

        info!(passkey_id = %our_passkey.id, "registered WebAuthn passkey");
        Ok(our_passkey)
    }

    /// Start passkey authentication for `user_id`.
    ///
    /// # Errors
    ///
    /// Returns [`StorageOpError`] if passkey lookup, challenge generation, or
    /// cache storage fails.
    #[instrument(skip_all, fields(rp_id = %self.config.rp_id))]
    pub async fn auth_start(&self, user_id: &str) -> Result<WebAuthnAuthOptions, StorageOpError> {
        let stored_passkeys = self.collect_passkeys(user_id).await?;
        let allow_ids: Vec<Vec<u8>> = stored_passkeys
            .into_iter()
            .map(|pk| pk.credential_id)
            .collect();

        let (options, pending) = start_authentication(&self.config, &allow_ids, &self.ctx)
            .map_err(|e| StorageOpError::Query(format!("WebAuthn auth start: {e}")))?;

        let session = self.next_entropy_hex(24)?;
        let expires_at = pending.expires_at_ms;
        self.cache
            .set(
                &auth_key(&session),
                AuthState {
                    user_id: user_id.to_string(),
                    pending,
                    expires_at,
                },
            )
            .await
            .map_err(|e| StorageOpError::Query(format!("cache set: {e}")))?;

        let public_key = serde_json::to_value(&options)
            .map_err(|e| StorageOpError::Parse(format!("serialize options: {e}")))?;

        debug!(
            allow_count = allow_ids.len(),
            "stored WebAuthn authentication ceremony"
        );
        Ok(WebAuthnAuthOptions {
            public_key,
            session,
        })
    }

    /// Verify an authentication assertion and update the stored sign counter.
    ///
    /// # Errors
    ///
    /// Returns [`StorageOpError`] if the session is invalid or expired, the
    /// passkey is missing, verification fails, or counter persistence fails.
    #[instrument(skip_all, fields(rp_id = %self.config.rp_id))]
    pub async fn auth_finish(
        &self,
        req: &WebAuthnAuthFinishRequest,
    ) -> Result<String, StorageOpError> {
        let session_id = req
            .session
            .as_deref()
            .ok_or_else(|| StorageOpError::Query("Missing session".into()))?;

        let state: AuthState = self
            .cache
            .take(&auth_key(session_id))
            .await
            .map_err(|e| StorageOpError::Query(format!("cache take: {e}")))?
            .ok_or_else(|| StorageOpError::Query("Invalid or expired session".into()))?;

        let response = parse_authentication_response(req)?;
        let raw_id_b64 = response.raw_id.as_deref().unwrap_or(&response.id);
        let cred_id = URL_SAFE_NO_PAD
            .decode(raw_id_b64)
            .map_err(|e| StorageOpError::Parse(format!("Invalid credential id: {e}")))?;

        let passkey = self
            .store
            .as_ref()
            .find_passkey_by_credential_id(&cred_id)
            .await
            .map_err(|e| StorageOpError::Query(e.to_string()))?
            .ok_or_else(|| StorageOpError::NotFound("Passkey not found".into()))?;

        if passkey.user_id != state.user_id {
            warn!("passkey credential does not belong to ceremony user");
            return Err(StorageOpError::Query(
                "Passkey does not match ceremony user".into(),
            ));
        }

        let mut stored_cred: StoredCredential =
            serde_cbor::from_slice(&passkey.credential_public_key)
                .map_err(|e| StorageOpError::Parse(format!("Deserialize passkey: {e}")))?;
        stored_cred.sign_count = passkey.counter;

        let verified = finish_authentication(
            &self.config,
            &state.pending,
            &stored_cred,
            &response,
            &self.ctx,
        )
        .map_err(|e| {
            warn!(error = %e, "WebAuthn assertion verification failed");
            StorageOpError::Query(format!("Verify authentication: {e}"))
        })?;

        self.store
            .as_ref()
            .update_passkey_counter(&passkey.id, verified.sign_count)
            .await
            .map_err(StorageOpError::Query)?;

        info!(
            passkey_id = %passkey.id,
            sign_count = verified.sign_count,
            "verified WebAuthn assertion"
        );
        Ok(state.user_id)
    }

    /// Start passkey-only login for the user matching `email`.
    ///
    /// # Errors
    ///
    /// Returns [`StorageOpError`] if the user does not exist or challenge
    /// creation fails.
    #[instrument(skip_all)]
    pub async fn passkey_login_start(
        &self,
        email: &str,
    ) -> Result<WebAuthnAuthOptions, StorageOpError> {
        let (user_id, _has_password) = self
            .store
            .as_ref()
            .find_user_by_email(email)
            .await
            .map_err(|e| StorageOpError::Query(e.to_string()))?
            .ok_or_else(|| StorageOpError::NotFound(format!("No user with email: {email}")))?;
        self.auth_start(&user_id).await
    }

    /// Complete passkey-only login.
    ///
    /// # Errors
    ///
    /// Returns [`StorageOpError`] if assertion verification fails.
    #[instrument(skip_all)]
    pub async fn passkey_login_finish(
        &self,
        req: &PasskeyLoginFinishRequest,
    ) -> Result<String, StorageOpError> {
        let auth_req = WebAuthnAuthFinishRequest {
            session: req.session.clone(),
            id: req.id.clone(),
            response: req.response.clone(),
        };
        self.auth_finish(&auth_req).await
    }

    /// Delete a passkey by identifier.
    ///
    /// # Errors
    ///
    /// Returns [`StorageOpError`] if deletion fails.
    #[instrument(skip_all)]
    pub async fn delete_passkey(&self, passkey_id: &str) -> Result<(), StorageOpError> {
        self.store
            .as_ref()
            .delete_passkey(passkey_id)
            .await
            .map_err(StorageOpError::Query)
    }

    /// Rename a passkey by identifier.
    ///
    /// # Errors
    ///
    /// Returns [`StorageOpError`] if the update fails.
    #[instrument(skip_all)]
    pub async fn rename_passkey(&self, passkey_id: &str, name: &str) -> Result<(), StorageOpError> {
        self.store
            .as_ref()
            .update_passkey_name(passkey_id, name)
            .await
            .map_err(StorageOpError::Query)
    }

    /// List all passkeys registered for `user_id`.
    ///
    /// # Errors
    ///
    /// Returns [`StorageOpError`] if the query fails.
    #[instrument(skip_all)]
    pub async fn list_passkeys(&self, user_id: &str) -> Result<Vec<Passkey>, StorageOpError> {
        let stored = self.collect_passkeys(user_id).await?;
        Ok(stored
            .into_iter()
            .map(|sk| Passkey {
                id: sk.id,
                user_id: sk.user_id,
                name: sk.name,
                credential_id: sk.credential_id,
                credential_public_key: sk.credential_public_key,
                counter: sk.counter,
                created_at: sk.created_at,
                last_used_at: sk.last_used_at,
            })
            .collect())
    }

    /// Collect all passkeys for one user.
    async fn collect_passkeys(&self, user_id: &str) -> Result<Vec<StoredPasskey>, StorageOpError> {
        let mut stream = self
            .store
            .as_ref()
            .find_passkeys_by_user(user_id)
            .await
            .map_err(|e| StorageOpError::Query(e.to_string()))?;
        let mut passkeys = Vec::new();
        while let Some(item) = stream.next().await {
            passkeys.push(item.map_err(|e| StorageOpError::Query(e.to_string()))?);
        }
        Ok(passkeys)
    }
}

/// Derive a stable user handle of at most 64 bytes for `user_id`.
fn stable_user_handle(user_id: &str) -> Vec<u8> {
    let bytes = user_id.as_bytes();
    if !bytes.is_empty() && bytes.len() <= 64 {
        bytes.to_vec()
    } else {
        Sha256::digest(bytes).to_vec()
    }
}

/// Parse a browser registration response from either the full wrapper shape or
/// the split `(id, response)` shape.
fn parse_registration_response(
    req: &WebAuthnRegisterFinishRequest,
) -> Result<RegistrationResponse, StorageOpError> {
    let response_json = req
        .response
        .as_ref()
        .ok_or_else(|| StorageOpError::Query("Missing response".into()))?;
    if let Ok(full) = serde_json::from_value::<RegistrationResponse>(response_json.clone()) {
        return Ok(full);
    }
    let inner: RegistrationAuthenticatorResponse = serde_json::from_value(response_json.clone())
        .map_err(|e| StorageOpError::Parse(format!("Parse response: {e}")))?;
    let id = req
        .id
        .clone()
        .ok_or_else(|| StorageOpError::Query("Missing credential id".into()))?;
    Ok(RegistrationResponse {
        raw_id: Some(id.clone()),
        id,
        cred_type: Some("public-key".to_string()),
        response: inner,
    })
}

/// Parse a browser authentication response from either the full wrapper shape
/// or the split `(id, response)` shape.
fn parse_authentication_response(
    req: &WebAuthnAuthFinishRequest,
) -> Result<AuthenticationResponse, StorageOpError> {
    let response_json = req
        .response
        .as_ref()
        .ok_or_else(|| StorageOpError::Query("Missing response".into()))?;
    if let Ok(full) = serde_json::from_value::<AuthenticationResponse>(response_json.clone()) {
        return Ok(full);
    }
    let inner: AuthenticationAuthenticatorResponse = serde_json::from_value(response_json.clone())
        .map_err(|e| StorageOpError::Parse(format!("Parse response: {e}")))?;
    let id = req
        .id
        .clone()
        .ok_or_else(|| StorageOpError::Query("Missing credential id".into()))?;
    Ok(AuthenticationResponse {
        raw_id: Some(id.clone()),
        id,
        cred_type: Some("public-key".to_string()),
        response: inner,
    })
}
