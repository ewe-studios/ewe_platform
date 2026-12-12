//! Authorization code and device code entities.

use crate::shared::clock::now_millis;
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use foundation_context::env::{EntropySource, EnvError};
use foundation_context::Ctx;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::time::Duration;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthorizationCode {
    pub code: String,
    pub user_id: String,
    pub client_id: String,
    pub redirect_uri: String,
    pub code_challenge: Option<String>,
    pub scope: String,
    pub nonce: Option<String>,
    pub expires_at: i64,
    pub created_at: i64,
}

impl AuthorizationCode {
    /// Build an authorization code for the OAuth flow.
    ///
    /// # Errors
    /// Returns [`EnvError`] when the context holds no effect environment or the
    /// entropy source fails.
    // An authorization code names each OAuth field explicitly, so the
    // constructor stays in one place with the stored row.
    #[expect(
        clippy::too_many_arguments,
        reason = "one explicit constructor for the OAuth code row"
    )]
    pub fn new(
        user_id: String,
        client_id: String,
        redirect_uri: String,
        code_challenge: Option<String>,
        scope: String,
        nonce: Option<String>,
        ttl: Duration,
        ctx: &Ctx,
    ) -> Result<Self, EnvError> {
        let entropy = ctx.require_env()?.entropy();
        let now = now_millis(ctx);
        Ok(Self {
            code: generate_random_code(64, entropy.as_ref())?,
            user_id,
            client_id,
            redirect_uri,
            code_challenge,
            scope,
            nonce,
            expires_at: now.saturating_add(i64::try_from(ttl.as_millis()).unwrap_or(i64::MAX)),
            created_at: now,
        })
    }

    #[must_use]
    pub fn is_expired(&self, ctx: &Ctx) -> bool {
        now_millis(ctx) >= self.expires_at
    }

    #[must_use]
    pub fn verify_pkce(&self, code_verifier: &str) -> bool {
        let Some(ref challenge) = self.code_challenge else {
            return true;
        };
        let mut hasher = Sha256::new();
        hasher.update(code_verifier.as_bytes());
        let computed = URL_SAFE_NO_PAD.encode(hasher.finalize());
        computed == *challenge
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceCode {
    pub device_code: String,
    pub user_code: String,
    pub client_id: String,
    pub scope: String,
    pub expires_at: i64,
    pub interval: u32,
    pub user_id: Option<String>,
    pub created_at: i64,
}

impl DeviceCode {
    /// Build a device code pair.
    ///
    /// # Errors
    /// Returns [`EnvError`] when the context holds no effect environment or the
    /// entropy source fails.
    pub fn new(
        client_id: String,
        scope: String,
        ttl: Duration,
        interval: u32,
        ctx: &Ctx,
    ) -> Result<Self, EnvError> {
        let entropy = ctx.require_env()?.entropy();
        let now = now_millis(ctx);
        Ok(Self {
            device_code: generate_random_code(64, entropy.as_ref())?,
            user_code: generate_user_code(entropy.as_ref())?,
            client_id,
            scope,
            expires_at: now.saturating_add(i64::try_from(ttl.as_millis()).unwrap_or(i64::MAX)),
            interval,
            user_id: None,
            created_at: now,
        })
    }

    #[must_use]
    pub fn is_expired(&self, ctx: &Ctx) -> bool {
        now_millis(ctx) >= self.expires_at
    }

    #[must_use]
    pub fn is_approved(&self) -> bool {
        self.user_id.is_some()
    }
}

fn generate_random_code(bytes: usize, entropy: &dyn EntropySource) -> Result<String, EnvError> {
    let mut buf = vec![0u8; bytes];
    entropy
        .fill(&mut buf)
        .map_err(|error| EnvError::source(&error))?;
    Ok(URL_SAFE_NO_PAD.encode(&buf))
}

fn generate_user_code(entropy: &dyn EntropySource) -> Result<String, EnvError> {
    const CHARS: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
    let mut bytes = [0u8; 8];
    entropy
        .fill(&mut bytes)
        .map_err(|error| EnvError::source(&error))?;
    let mut code = String::with_capacity(9);
    for (index, byte) in bytes.iter().enumerate() {
        if index == 4 {
            code.push('-');
        }
        code.push(CHARS[usize::from(*byte) % CHARS.len()] as char);
    }
    Ok(code)
}
