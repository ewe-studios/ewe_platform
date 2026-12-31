//! OpenID Connect (OIDC) discovery, JSON Web Key Set (JWKS), and PKCE
//! Authorization Code helpers for Auth Core.
//!
//! Authorization codes and PKCE challenges are stored inside [`AuthStateDo`]
//! and consumed with atomic single-use `take` so replayed or concurrent token
//! exchanges fail closed.

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine as _;
use ed25519_compact::{KeyPair, Seed};
use foundation_context::Ctx;
use foundation_db::core::storage_provider::{DataValue, KeyValueStore as _, QueryStore as _};
use foundation_db::D1WasmStorage;
use futures_lite::StreamExt;
use serde::{Deserialize, Serialize};
use sha2::{Digest as _, Sha256};
use tracing::{debug, info, instrument, warn};

use crate::auth_state_do::DoAuthStateKvStore;

/// Key identifier published in `/.well-known/jwks.json` and JWT headers.
pub const OIDC_SIGNING_KID: &str = "auth-core-ed25519-v1";

/// Default authorization code time to live (TTL) in milliseconds (5 minutes).
pub const AUTH_CODE_TTL_MS: i64 = 300_000;

/// Default access and identity token lifetime in seconds (15 minutes).
pub const TOKEN_TTL_SECONDS: i64 = 900;

/// SQL statement that creates the tenant OAuth client table in D1.
pub const CREATE_HYBRID_OAUTH_CLIENTS_SQL: &str = "\
CREATE TABLE IF NOT EXISTS hybrid_oauth_clients (
    client_id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    tenant_id TEXT NOT NULL,
    redirect_uris_json TEXT NOT NULL,
    allowed_scopes TEXT NOT NULL DEFAULT 'openid profile email',
    created_at INTEGER NOT NULL
);";

/// Registered OAuth 2.0 / OIDC tenant client stored in D1.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HybridOAuthClient {
    /// Public OAuth client identifier.
    pub client_id: String,
    /// Human-readable client display name.
    pub name: String,
    /// Tenant identifier bound to this client.
    pub tenant_id: String,
    /// Allowed exact redirect URIs.
    pub redirect_uris: Vec<String>,
    /// Space-delimited allowed scopes.
    pub allowed_scopes: String,
}

/// Single-use authorization code payload persisted in [`AuthStateDo`].
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PendingAuthCode {
    /// OAuth client identifier.
    pub client_id: String,
    /// Authenticated user identifier.
    pub user_id: String,
    /// Authenticated user email address.
    pub email: String,
    /// Tenant identifier bound to the authorization grant.
    pub tenant_id: String,
    /// Roles held by the user in the bound tenant.
    pub roles: Vec<String>,
    /// Exact redirect URI from `/oauth/authorize`.
    pub redirect_uri: String,
    /// PKCE `S256` code challenge.
    pub code_challenge: String,
    /// Granted scope string.
    pub scope: String,
    /// Optional OIDC nonce echoed into `id_token`.
    pub nonce: Option<String>,
    /// Expiration timestamp in Unix seconds.
    pub expires_at_secs: i64,
}

/// Deterministic Ed25519 key pair derived from the runtime secret bag.
#[derive(Clone)]
pub struct OidcSigner {
    keypair: KeyPair,
    jwk_x: String,
}

impl OidcSigner {
    /// Derive the Ed25519 signing key pair from the runtime session secret.
    #[must_use]
    pub fn from_secret(secret: &str) -> Self {
        let mut hasher = Sha256::new();
        hasher.update(b"foundation_auth:cf_hybrid_oidc_ed25519:v1:");
        hasher.update(secret.as_bytes());
        let seed_bytes: [u8; 32] = hasher.finalize().into();
        let keypair = KeyPair::from_seed(Seed::new(seed_bytes));
        let jwk_x = URL_SAFE_NO_PAD.encode(keypair.pk.as_ref());
        Self { keypair, jwk_x }
    }

    /// Build the RFC 7517 JSON Web Key Set (JWKS) response document.
    #[must_use]
    pub fn jwks_json(&self) -> serde_json::Value {
        serde_json::json!({
            "keys": [{
                "kty": "OKP",
                "crv": "Ed25519",
                "use": "sig",
                "kid": OIDC_SIGNING_KID,
                "alg": "EdDSA",
                "x": self.jwk_x,
            }]
        })
    }

    /// Sign a JSON claims object as an RFC 8037 EdDSA JSON Web Token (JWT).
    pub fn sign_jwt(&self, claims: &serde_json::Value) -> Result<String, String> {
        let header = serde_json::json!({
            "alg": "EdDSA",
            "typ": "JWT",
            "kid": OIDC_SIGNING_KID,
        });
        let header_b64 = URL_SAFE_NO_PAD.encode(
            serde_json::to_vec(&header).map_err(|err| format!("header encode failed: {err}"))?,
        );
        let payload_b64 = URL_SAFE_NO_PAD.encode(
            serde_json::to_vec(claims).map_err(|err| format!("claims encode failed: {err}"))?,
        );
        let signing_input = format!("{header_b64}.{payload_b64}");
        let signature = self.keypair.sk.sign(signing_input.as_bytes(), None);
        let sig_b64 = URL_SAFE_NO_PAD.encode(signature.as_ref());
        Ok(format!("{signing_input}.{sig_b64}"))
    }
}

/// Build the OpenID Connect discovery document for `issuer_url`.
#[must_use]
pub fn discovery_document(issuer_url: &str) -> serde_json::Value {
    let base = issuer_url.trim_end_matches('/');
    serde_json::json!({
        "issuer": base,
        "authorization_endpoint": format!("{base}/oauth/authorize"),
        "token_endpoint": format!("{base}/oauth/token"),
        "jwks_uri": format!("{base}/.well-known/jwks.json"),
        "userinfo_endpoint": format!("{base}/auth/v1/userinfo"),
        "response_types_supported": ["code"],
        "subject_types_supported": ["public"],
        "id_token_signing_alg_values_supported": ["EdDSA"],
        "token_endpoint_auth_methods_supported": ["none", "client_secret_post"],
        "code_challenge_methods_supported": ["S256"],
        "scopes_supported": ["openid", "profile", "email"],
    })
}

/// Upsert a tenant OAuth client in D1.
#[instrument(skip(storage, client), fields(client_id = %client.client_id, tenant_id = %client.tenant_id))]
pub async fn upsert_client(
    storage: &D1WasmStorage,
    client: &HybridOAuthClient,
    now_ms: i64,
) -> Result<(), String> {
    let uris_json = serde_json::to_string(&client.redirect_uris)
        .map_err(|err| format!("redirect_uris serialization failed: {err}"))?;
    storage
        .execute(
            "INSERT INTO hybrid_oauth_clients \
             (client_id, name, tenant_id, redirect_uris_json, allowed_scopes, created_at) \
             VALUES (?, ?, ?, ?, ?, ?) \
             ON CONFLICT(client_id) DO UPDATE SET \
             name = excluded.name, \
             tenant_id = excluded.tenant_id, \
             redirect_uris_json = excluded.redirect_uris_json, \
             allowed_scopes = excluded.allowed_scopes",
            &[
                DataValue::Text(client.client_id.clone()),
                DataValue::Text(client.name.clone()),
                DataValue::Text(client.tenant_id.clone()),
                DataValue::Text(uris_json),
                DataValue::Text(client.allowed_scopes.clone()),
                DataValue::Integer(now_ms),
            ],
        )
        .await
        .map_err(|err| format!("client upsert failed: {err}"))?;
    info!(client_id = %client.client_id, tenant_id = %client.tenant_id, "registered tenant OAuth client");
    Ok(())
}

/// Look up a registered tenant OAuth client in D1.
pub async fn find_client(
    storage: &D1WasmStorage,
    client_id: &str,
) -> Result<Option<HybridOAuthClient>, String> {
    let mut stream = storage
        .query(
            "SELECT client_id, name, tenant_id, redirect_uris_json, allowed_scopes \
             FROM hybrid_oauth_clients WHERE client_id = ?",
            &[DataValue::Text(client_id.to_string())],
        )
        .await
        .map_err(|err| format!("client lookup failed: {err}"))?;
    match stream.next().await {
        Some(Ok(row)) => {
            let uris_json: String = row.get_by_name("redirect_uris_json").unwrap_or_default();
            let redirect_uris: Vec<String> = serde_json::from_str(&uris_json).unwrap_or_default();
            Ok(Some(HybridOAuthClient {
                client_id: row.get_by_name("client_id").unwrap_or_default(),
                name: row.get_by_name("name").unwrap_or_default(),
                tenant_id: row.get_by_name("tenant_id").unwrap_or_default(),
                redirect_uris,
                allowed_scopes: row
                    .get_by_name("allowed_scopes")
                    .unwrap_or_else(|_| "openid profile email".to_string()),
            }))
        }
        Some(Err(err)) => Err(format!("client row read failed: {err}")),
        None => Ok(None),
    }
}

/// Compute the PKCE `S256` challenge for a verifier string.
#[must_use]
pub fn pkce_s256(verifier: &str) -> String {
    let digest = Sha256::digest(verifier.as_bytes());
    URL_SAFE_NO_PAD.encode(digest)
}

/// Store a single-use authorization code in [`AuthStateDo`].
#[instrument(skip(kv, pending), fields(client_id = %pending.client_id, tenant_id = %pending.tenant_id))]
pub async fn store_auth_code(
    kv: &DoAuthStateKvStore,
    code: &str,
    pending: &PendingAuthCode,
) -> Result<(), String> {
    let key = format!("oauth_code:{code}");
    kv.set_with_ttl(&key, pending, AUTH_CODE_TTL_MS)
        .await
        .map_err(|err| format!("failed to persist authorization code in AuthStateDo: {err}"))?;
    debug!(client_id = %pending.client_id, "stored authorization code in AuthStateDo");
    Ok(())
}

/// Atomically consume a single-use authorization code from [`AuthStateDo`].
#[instrument(skip(kv))]
pub async fn take_auth_code(
    kv: &DoAuthStateKvStore,
    code: &str,
) -> Result<Option<PendingAuthCode>, String> {
    let key = format!("oauth_code:{code}");
    let taken: Option<PendingAuthCode> = kv
        .take(&key)
        .await
        .map_err(|err| format!("failed to consume authorization code from AuthStateDo: {err}"))?;
    if taken.is_none() {
        warn!("authorization code missing or already consumed");
    }
    Ok(taken)
}

/// Generate a cryptographically random URL-safe authorization code using `ctx`.
pub fn generate_auth_code(ctx: &Ctx) -> Result<String, String> {
    let env = ctx
        .require_env()
        .map_err(|err| format!("host effect bundle missing: {err}"))?;
    let mut bytes = [0u8; 32];
    env.entropy()
        .fill(&mut bytes)
        .map_err(|err| format!("entropy fill failed: {err}"))?;
    Ok(URL_SAFE_NO_PAD.encode(bytes))
}
