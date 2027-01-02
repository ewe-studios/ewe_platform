//! Embedded sign-in helpers for TenantApp Two.
//!
//! Covers the three embedding strategies (`inline`, `popup`, and `iframe`)
//! while keeping PKCE `code_verifier` secrets server-side and checking
//! exact origins on popup `postMessage` relays.

use foundation_context::Ctx;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::config::AppConfig;
use crate::oidc::{build_authorize_url_for, create_login_transaction, pkce_s256};

/// Request body for `POST /api/embed/tx`.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct EmbedTxRequest {
    /// Optional safe relative post-login path.
    #[serde(default)]
    pub return_to: Option<String>,
}

/// Public response body for `POST /api/embed/tx`.
///
/// The PKCE `code_verifier` never leaves the signed server-side cookie.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct EmbedTxResponse {
    /// Authorization URL using `/callback` for full-page or inline redirect fallback.
    pub authorize_url: String,
    /// Authorization URL using `/popup-callback` for Hosted Popup sign-in.
    pub popup_authorize_url: String,
    /// Authorization URL using `/popup-callback` for Sandboxed Iframe sign-in.
    pub iframe_authorize_url: String,
    /// CSRF state bound to the signed transaction cookie.
    pub state: String,
    /// OIDC nonce bound to the signed transaction cookie.
    pub nonce: String,
    /// RFC 7636 PKCE `S256` challenge.
    pub code_challenge: String,
    /// Always `S256`.
    pub code_challenge_method: &'static str,
    /// Lifetime of the transaction cookie in seconds.
    pub expires_in: i64,
}

/// Request body for `POST /api/embed/session/verify`.
#[derive(Debug, Clone, Deserialize)]
pub struct EmbedVerifyRequest {
    /// Signed tenant access token issued by Auth Core.
    pub access_token: String,
    /// Signed identity token issued by Auth Core.
    pub id_token: String,
    /// Token type reported by the issuer (defaults to `Bearer`).
    #[serde(default = "default_token_type")]
    pub token_type: String,
    /// Token lifetime in seconds reported by the issuer (defaults to 900).
    #[serde(default = "default_expires_in")]
    pub expires_in: i64,
    /// Granted OAuth scopes.
    #[serde(default)]
    pub scope: String,
}

fn default_token_type() -> String {
    "Bearer".to_string()
}

fn default_expires_in() -> i64 {
    900
}

/// Build the public non-secret configuration payload for `GET /api/embed/config`.
#[must_use]
pub fn embed_config_json(config: &AppConfig) -> Value {
    json!({
        "app": "tenantapp-two",
        "tenant_id": config.tenant_id,
        "tenant_name": config.tenant_name,
        "issuer_url": config.issuer_url,
        "issuer_origin": config.issuer_origin(),
        "app_origin": config.app_origin(),
        "client_id": config.client_id,
        "redirect_uri": config.callback_url(),
        "popup_redirect_uri": config.popup_callback_url(),
        "sign_in_methods_endpoint": "/api/embed/sign-in-methods",
        "upstream_sign_in_methods_url": format!(
            "{}/api/auth/sign-in-methods?tenant={}&client_id={}",
            config.issuer_url,
            urlencoding::encode(&config.tenant_id),
            urlencoding::encode(&config.client_id),
        ),
        "strategies": [
            {
                "id": "inline",
                "label": "Inline Component",
                "requires_cors": true,
                "requires_frame_ancestors": false
            },
            {
                "id": "popup",
                "label": "Hosted Popup",
                "requires_cors": false,
                "requires_frame_ancestors": false
            },
            {
                "id": "iframe",
                "label": "Sandboxed Iframe",
                "requires_cors": false,
                "requires_frame_ancestors": true
            }
        ],
    })
}

/// Mint a PKCE transaction for embedded strategies without exposing `code_verifier`.
pub fn create_embed_tx(
    config: &AppConfig,
    return_to: Option<&str>,
    ctx: &Ctx,
) -> Result<(EmbedTxResponse, String), String> {
    let (tx, signed_cookie) = create_login_transaction(config, return_to, ctx)?;
    let callback_uri = config.callback_url();
    let popup_uri = config.popup_callback_url();
    let authorize_url = build_authorize_url_for(config, &tx, &callback_uri);
    let popup_authorize_url = build_authorize_url_for(config, &tx, &popup_uri);
    let code_challenge = pkce_s256(&tx.code_verifier);
    let payload = EmbedTxResponse {
        authorize_url,
        popup_authorize_url: popup_authorize_url.clone(),
        iframe_authorize_url: popup_authorize_url,
        state: tx.state,
        nonce: tx.nonce,
        code_challenge,
        code_challenge_method: "S256",
        expires_in: config.tx_ttl_secs,
    };
    Ok((payload, signed_cookie))
}

/// Return the explicit fallback payload when Auth Core has not exposed sign-in-methods yet.
#[must_use]
pub fn sign_in_methods_unavailable_json(config: &AppConfig, upstream_status: Option<u16>) -> Value {
    json!({
        "available": false,
        "tenant_id": config.tenant_id,
        "upstream_status": upstream_status,
        "reason": "sign_in_methods_api_unavailable",
        "message": "Auth Core tenant sign-in-methods API is not available yet.",
        "fallback_methods": ["password", "passkey", "magic_link", "email_otp"],
    })
}

/// Escape a string as a safe JSON literal suitable for inline `<script>` tags.
#[must_use]
pub fn js_string_literal(value: &str) -> String {
    serde_json::to_string(value)
        .unwrap_or_else(|_| "\"\"".to_string())
        .replace('<', "\\u003c")
        .replace('>', "\\u003e")
        .replace('&', "\\u0026")
}
