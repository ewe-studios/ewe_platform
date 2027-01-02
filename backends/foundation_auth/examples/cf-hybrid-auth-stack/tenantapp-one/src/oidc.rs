//! OpenID Connect (OIDC) Proof Key for Code Exchange (PKCE), signed
//! transaction cookie, and JSON Web Key Set (JWKS) verification helpers.

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine as _;
use foundation_auth::{Jwks, VerifiedClaims};
use foundation_context::Ctx;
use hmac::{Hmac, KeyInit as _, Mac as _};
use serde::{Deserialize, Serialize};
use sha2::{Digest as _, Sha256};
use subtle::ConstantTimeEq as _;

use crate::config::{sanitize_return_to, AppConfig};

type HmacSha256 = Hmac<Sha256>;

/// Cookie name that holds the signed OIDC PKCE transaction state.
pub const OIDC_TX_COOKIE: &str = "tenantapp_one_oidc_tx";

/// Cookie name that holds the verified tenant access token session.
pub const SESSION_COOKIE: &str = "tenantapp_one_session";

/// Signed transaction payload stored in [`OIDC_TX_COOKIE`].
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PendingOidcTx {
    /// Random CSRF state token echoed on `/callback`.
    pub state: String,
    /// PKCE code verifier sent only to `/oauth/token`.
    pub code_verifier: String,
    /// Random nonce validated inside `id_token`.
    pub nonce: String,
    /// Safe relative post-login path.
    #[serde(default = "default_return_to")]
    pub return_to: String,
    /// Expiration timestamp in Unix seconds.
    pub exp: i64,
}

fn default_return_to() -> String {
    "/".to_string()
}

/// Token response returned by Auth Core `/oauth/token`.
#[derive(Debug, Clone, Deserialize)]
pub struct TokenExchangeResponse {
    /// Signed tenant access token (JWT).
    pub access_token: String,
    /// Signed identity token (JWT).
    pub id_token: String,
    /// Token type (typically `Bearer`).
    pub token_type: String,
    /// Token lifetime in seconds.
    pub expires_in: i64,
    /// Granted OAuth scopes.
    #[serde(default)]
    pub scope: String,
}

/// Return the current Unix timestamp in seconds from the injected clock.
#[must_use]
pub fn now_seconds(ctx: &Ctx) -> i64 {
    foundation_compact::time::unix_seconds(ctx.clock().wall_now())
}

/// Generate a URL-safe random string using the entropy source in `ctx`.
pub fn random_url_safe(ctx: &Ctx, len: usize) -> Result<String, String> {
    let env = ctx
        .require_env()
        .map_err(|err| format!("host effect bundle missing: {err}"))?;
    let mut bytes = vec![0u8; len];
    env.entropy()
        .fill(&mut bytes)
        .map_err(|err| format!("entropy fill failed: {err}"))?;
    Ok(URL_SAFE_NO_PAD.encode(bytes))
}

/// Compute the RFC 7636 PKCE `S256` challenge for a code verifier.
#[must_use]
pub fn pkce_s256(verifier: &str) -> String {
    let digest = Sha256::digest(verifier.as_bytes());
    URL_SAFE_NO_PAD.encode(digest)
}

/// Serialize and sign a [`PendingOidcTx`] cookie value with HMAC-SHA256.
pub fn sign_tx_cookie(tx: &PendingOidcTx, secret: &str) -> Result<String, String> {
    let payload_bytes =
        serde_json::to_vec(tx).map_err(|err| format!("tx serialization failed: {err}"))?;
    let payload_b64 = URL_SAFE_NO_PAD.encode(payload_bytes);
    let mut mac =
        HmacSha256::new_from_slice(secret.as_bytes()).map_err(|err| format!("HMAC init: {err}"))?;
    mac.update(payload_b64.as_bytes());
    let sig_b64 = URL_SAFE_NO_PAD.encode(mac.finalize().into_bytes());
    Ok(format!("{payload_b64}.{sig_b64}"))
}

/// Verify an HMAC-SHA256 signed [`PendingOidcTx`] cookie value and check expiry.
pub fn verify_tx_cookie(
    raw: &str,
    secret: &str,
    now_secs: i64,
) -> Result<PendingOidcTx, String> {
    let (payload_b64, sig_b64) = raw
        .split_once('.')
        .ok_or_else(|| "malformed OIDC transaction cookie".to_string())?;
    let mut mac =
        HmacSha256::new_from_slice(secret.as_bytes()).map_err(|err| format!("HMAC init: {err}"))?;
    mac.update(payload_b64.as_bytes());
    let expected = mac.finalize().into_bytes();
    let provided = URL_SAFE_NO_PAD
        .decode(sig_b64)
        .map_err(|_| "invalid OIDC transaction cookie signature encoding".to_string())?;
    if !bool::from(expected.as_slice().ct_eq(provided.as_slice())) {
        return Err("invalid OIDC transaction cookie signature".to_string());
    }
    let payload_bytes = URL_SAFE_NO_PAD
        .decode(payload_b64)
        .map_err(|_| "invalid OIDC transaction cookie payload".to_string())?;
    let tx: PendingOidcTx = serde_json::from_slice(&payload_bytes)
        .map_err(|err| format!("invalid OIDC transaction JSON: {err}"))?;
    if tx.exp <= now_secs {
        return Err("OIDC transaction expired".to_string());
    }
    Ok(tx)
}

/// Build the full-page Auth Core `/oauth/authorize` redirect URL.
#[must_use]
pub fn build_authorize_url(config: &AppConfig, tx: &PendingOidcTx) -> String {
    let code_challenge = pkce_s256(&tx.code_verifier);
    let redirect_uri = config.callback_url();
    format!(
        "{}/oauth/authorize?response_type=code&client_id={}&redirect_uri={}&scope={}&state={}&nonce={}&code_challenge={}&code_challenge_method=S256&tenant_id={}",
        config.issuer_url,
        urlencoding::encode(&config.client_id),
        urlencoding::encode(&redirect_uri),
        urlencoding::encode("openid profile email"),
        urlencoding::encode(&tx.state),
        urlencoding::encode(&tx.nonce),
        urlencoding::encode(&code_challenge),
        urlencoding::encode(&config.tenant_id),
    )
}

/// Build the `application/x-www-form-urlencoded` body for `/oauth/token`.
#[must_use]
pub fn build_token_exchange_body(config: &AppConfig, code: &str, code_verifier: &str) -> String {
    let redirect_uri = config.callback_url();
    format!(
        "grant_type=authorization_code&code={}&redirect_uri={}&client_id={}&code_verifier={}",
        urlencoding::encode(code),
        urlencoding::encode(&redirect_uri),
        urlencoding::encode(&config.client_id),
        urlencoding::encode(code_verifier),
    )
}

/// Mint a new PKCE transaction and its signed cookie header value.
pub fn create_login_transaction(
    config: &AppConfig,
    return_to: Option<&str>,
    ctx: &Ctx,
) -> Result<(PendingOidcTx, String), String> {
    let tx = PendingOidcTx {
        state: random_url_safe(ctx, 24)?,
        code_verifier: random_url_safe(ctx, 32)?,
        nonce: random_url_safe(ctx, 24)?,
        return_to: sanitize_return_to(return_to),
        exp: now_seconds(ctx) + config.tx_ttl_secs,
    };
    let signed_cookie = sign_tx_cookie(&tx, &config.state_secret)?;
    Ok((tx, signed_cookie))
}

/// Validate a callback state parameter against the transaction cookie in constant time.
pub fn verify_callback_state(tx: &PendingOidcTx, state: &str) -> Result<(), String> {
    if !bool::from(tx.state.as_bytes().ct_eq(state.as_bytes())) {
        return Err("OIDC state mismatch".to_string());
    }
    Ok(())
}

/// Decode the optional `kid` header claim from an unverified JWT string.
#[must_use]
pub fn decode_jwt_kid(token: &str) -> Option<String> {
    let header_b64 = token.split('.').next()?;
    let bytes = URL_SAFE_NO_PAD.decode(header_b64).ok()?;
    let val: serde_json::Value = serde_json::from_slice(&bytes).ok()?;
    val.get("kid")
        .and_then(serde_json::Value::as_str)
        .map(ToOwned::to_owned)
}

/// Verify a JWT against an Auth Core JWKS JSON payload.
pub fn verify_jwt_with_jwks_json(
    config: &AppConfig,
    jwks_json: &str,
    token: &str,
    now_secs: i64,
) -> Result<VerifiedClaims, (u16, String)> {
    let jwks = Jwks::from_json(jwks_json)
        .map_err(|err| (502, format!("invalid JWKS payload: {err}")))?;
    let kid = decode_jwt_kid(token);
    let jwk = match kid.as_deref() {
        Some(k) => jwks
            .keys
            .iter()
            .find(|key| key.key_id == k)
            .ok_or_else(|| (401, format!("unknown signing key id: {k}")))?,
        None => jwks
            .keys
            .first()
            .ok_or_else(|| (401, "JWKS contains no verification keys".to_string()))?,
    };
    let verifier = jwk
        .to_verifier(Some(&config.issuer_url), Some(&config.client_id))
        .map_err(|err| (401, format!("failed to build JWT verifier: {err}")))?;
    let now_u64 = u64::try_from(now_secs.max(0)).unwrap_or(0);
    verifier
        .verify_at(token, now_u64)
        .map_err(|err| (401, format!("JWT verification failed: {err}")))
}

/// Enforce that the token's `tenant_id` claim matches the configured tenant.
pub fn verify_tenant_claim(
    claims: &VerifiedClaims,
    expected_tenant_id: &str,
) -> Result<(), (u16, String)> {
    let token_tenant = claims
        .custom
        .get("tenant_id")
        .and_then(serde_json::Value::as_str);
    match token_tenant {
        Some(t) if t == expected_tenant_id => Ok(()),
        Some(other) => Err((
            403,
            format!(
                "tenant isolation violation: token tenant '{other}' cannot access tenant '{expected_tenant_id}'"
            ),
        )),
        None => Err((
            403,
            "tenant isolation violation: token missing tenant_id claim".to_string(),
        )),
    }
}

/// Enforce that an API bearer token carries `token_use: "tenant_access"`.
///
/// This blocks presenting an `id_token` to protected product endpoints.
pub fn verify_access_token_use(claims: &VerifiedClaims) -> Result<(), (u16, String)> {
    match claims
        .custom
        .get("token_use")
        .and_then(serde_json::Value::as_str)
    {
        Some("tenant_access") => Ok(()),
        Some(other) => Err((
            401,
            format!("invalid token_use '{other}': expected 'tenant_access'"),
        )),
        None => Err((
            401,
            "invalid token: missing 'token_use' claim (expected 'tenant_access')".to_string(),
        )),
    }
}

/// Extract the verified `email` claim if present.
#[must_use]
pub fn claim_email(claims: &VerifiedClaims) -> Option<String> {
    claims
        .custom
        .get("email")
        .and_then(serde_json::Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned)
}

/// Extract any issuer-supplied roles solely for informational audit display.
///
/// Local authorization never reads these issuer roles.
#[must_use]
pub fn claim_issuer_roles(claims: &VerifiedClaims) -> Vec<String> {
    claims
        .custom
        .get("roles")
        .and_then(serde_json::Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(serde_json::Value::as_str)
                .map(ToOwned::to_owned)
                .collect()
        })
        .unwrap_or_default()
}
