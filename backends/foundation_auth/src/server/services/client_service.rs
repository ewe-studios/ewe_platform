//! OAuth client management service.

use crate::shared::clock::now_millis;
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use foundation_context::env::EntropySource;
use foundation_context::Ctx;

use super::super::models::client::hex_sha256;
use super::super::models::OAuthClient;

#[derive(Debug)]
pub enum ClientServiceError {
    Storage(String),
    NotFound,
    Env(String),
}

impl core::fmt::Display for ClientServiceError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Storage(s) => write!(f, "Storage error: {s}"),
            Self::NotFound => write!(f, "Client not found"),
            Self::Env(s) => write!(f, "Effect environment error: {s}"),
        }
    }
}

impl std::error::Error for ClientServiceError {}

/// `POST /oauth/clients` — build an OAuth client record and its secret.
///
/// # Errors
///
/// Returns [`ClientServiceError::Env`] when the effect environment is missing
/// or an entropy source fails.
pub fn create_client_record(
    name: &str,
    redirect_uris: Vec<String>,
    grant_types: Vec<String>,
    scopes: Vec<String>,
    is_public: bool,
    ctx: &Ctx,
) -> Result<(OAuthClient, String), ClientServiceError> {
    let env = ctx
        .require_env()
        .map_err(|e| ClientServiceError::Env(e.to_string()))?;
    let client_id = env.ids().next_id().to_string();
    let secret = generate_client_secret(env.entropy().as_ref())?;
    let secret_hash = hex_sha256(&secret);

    let client = OAuthClient {
        id: client_id,
        name: name.to_string(),
        client_secret_hash: secret_hash,
        redirect_uris,
        grant_types,
        scopes,
        allowed_audiences: Vec::new(),
        is_public,
        created_at: now_millis(ctx),
    };

    Ok((client, secret))
}

fn generate_client_secret(entropy: &dyn EntropySource) -> Result<String, ClientServiceError> {
    let mut bytes = [0u8; 32];
    entropy
        .fill(&mut bytes)
        .map_err(|e| ClientServiceError::Env(e.to_string()))?;
    Ok(URL_SAFE_NO_PAD.encode(bytes))
}
