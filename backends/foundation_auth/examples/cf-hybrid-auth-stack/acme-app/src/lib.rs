//! Independent tenant product Cloudflare Worker (Worker 3 of the hybrid stack).
//!
//! This Worker has zero platform bindings: no D1, no Durable Objects, no
//! `SEND_EMAIL`, no `SECRETS_VAULT`, and no `AUTH_CORE` Service Binding.
//! It implements a cross-origin OpenID Connect (OIDC) Authorization Code +
//! Proof Key for Code Exchange (PKCE) login flow against `AUTH_ISSUER_URL`,
//! verifies returned JSON Web Tokens (JWTs) against `/.well-known/jwks.json`,
//! rejects replayed authorization codes, and enforces strict tenant isolation.

#![cfg(target_family = "wasm")]

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine as _;
use foundation_auth::{Jwks, VerifiedClaims};
use foundation_context::Ctx;
use hmac::{Hmac, KeyInit as _, Mac as _};
use serde::{Deserialize, Serialize};
use sha2::{Digest as _, Sha256};
use subtle::ConstantTimeEq as _;
use tracing::{debug, info, instrument, warn};
use url::Url;
use worker::{event, Context, Env, Fetch, Headers, Method, Request, RequestInit, Response, Result};

type HmacSha256 = Hmac<Sha256>;

const OIDC_TX_COOKIE: &str = "acme_oidc_tx";
const SESSION_COOKIE: &str = "acme_session";
const TX_TTL_SECS: i64 = 300;

#[derive(Debug, Clone)]
struct AppConfig {
    issuer_url: String,
    app_base_url: String,
    client_id: String,
    tenant_id: String,
    tenant_name: String,
    state_secret: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct PendingOidcTx {
    state: String,
    code_verifier: String,
    nonce: String,
    exp: i64,
}

#[derive(Debug, Deserialize)]
struct TokenExchangeResponse {
    access_token: String,
    id_token: String,
    token_type: String,
    expires_in: i64,
    #[serde(default)]
    scope: String,
}

fn env_string(env: &Env, name: &str) -> Option<String> {
    env.secret(name)
        .ok()
        .map(|v| v.to_string())
        .or_else(|| env.var(name).ok().map(|v| v.to_string()))
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
}

fn load_config(env: &Env, req_url: &Url) -> std::result::Result<AppConfig, String> {
    let issuer_url = env_string(env, "AUTH_ISSUER_URL")
        .ok_or_else(|| "AUTH_ISSUER_URL variable is required".to_string())?
        .trim_end_matches('/')
        .to_string();
    let app_base_url = env_string(env, "APP_BASE_URL")
        .unwrap_or_else(|| req_url.origin().ascii_serialization())
        .trim_end_matches('/')
        .to_string();
    let client_id = env_string(env, "OIDC_CLIENT_ID")
        .ok_or_else(|| "OIDC_CLIENT_ID variable is required".to_string())?;
    let tenant_id = env_string(env, "TENANT_ID")
        .ok_or_else(|| "TENANT_ID variable is required".to_string())?;
    let tenant_name = env_string(env, "TENANT_NAME").unwrap_or_else(|| tenant_id.clone());
    let state_secret = env_string(env, "APP_STATE_SECRET")
        .ok_or_else(|| "APP_STATE_SECRET secret is required".to_string())?;
    Ok(AppConfig {
        issuer_url,
        app_base_url,
        client_id,
        tenant_id,
        tenant_name,
        state_secret,
    })
}

fn now_seconds(ctx: &Ctx) -> i64 {
    foundation_compact::time::unix_seconds(ctx.clock().wall_now())
}

fn json_response(body: &serde_json::Value, status: u16) -> Result<Response> {
    let headers = Headers::new();
    headers.set("Content-Type", "application/json")?;
    let serialized = serde_json::to_string(body).unwrap_or_else(|_| "{}".to_string());
    Ok(Response::ok(serialized)?
        .with_status(status)
        .with_headers(headers))
}

fn random_url_safe(ctx: &Ctx, len: usize) -> std::result::Result<String, String> {
    let env = ctx
        .require_env()
        .map_err(|err| format!("host effect bundle missing: {err}"))?;
    let mut bytes = vec![0u8; len];
    env.entropy()
        .fill(&mut bytes)
        .map_err(|err| format!("entropy fill failed: {err}"))?;
    Ok(URL_SAFE_NO_PAD.encode(bytes))
}

fn pkce_s256(verifier: &str) -> String {
    let digest = Sha256::digest(verifier.as_bytes());
    URL_SAFE_NO_PAD.encode(digest)
}

fn sign_tx_cookie(tx: &PendingOidcTx, secret: &str) -> std::result::Result<String, String> {
    let payload_bytes =
        serde_json::to_vec(tx).map_err(|err| format!("tx serialization failed: {err}"))?;
    let payload_b64 = URL_SAFE_NO_PAD.encode(payload_bytes);
    let mut mac =
        HmacSha256::new_from_slice(secret.as_bytes()).map_err(|err| format!("HMAC init: {err}"))?;
    mac.update(payload_b64.as_bytes());
    let sig_b64 = URL_SAFE_NO_PAD.encode(mac.finalize().into_bytes());
    Ok(format!("{payload_b64}.{sig_b64}"))
}

fn verify_tx_cookie(
    raw: &str,
    secret: &str,
    now_secs: i64,
) -> std::result::Result<PendingOidcTx, String> {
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

fn extract_cookie(req: &Request, name: &str) -> Option<String> {
    let header = req.headers().get("Cookie").ok().flatten()?;
    for part in header.split(';') {
        if let Some((k, v)) = part.trim().split_once('=') {
            if k.trim() == name {
                let value = v.trim();
                if !value.is_empty() {
                    return Some(value.to_string());
                }
            }
        }
    }
    None
}

fn extract_bearer(req: &Request) -> Option<String> {
    let header = req.headers().get("Authorization").ok().flatten()?;
    let trimmed = header.trim();
    let token = trimmed
        .strip_prefix("Bearer ")
        .or_else(|| trimmed.strip_prefix("bearer "))?
        .trim();
    (!token.is_empty()).then(|| token.to_string())
}

fn decode_jwt_kid(token: &str) -> Option<String> {
    let header_b64 = token.split('.').next()?;
    let bytes = URL_SAFE_NO_PAD.decode(header_b64).ok()?;
    let val: serde_json::Value = serde_json::from_slice(&bytes).ok()?;
    val.get("kid")
        .and_then(serde_json::Value::as_str)
        .map(ToOwned::to_owned)
}

#[instrument(skip(config, ctx))]
async fn fetch_and_verify_jwt(
    config: &AppConfig,
    token: &str,
    ctx: &Ctx,
) -> std::result::Result<VerifiedClaims, (u16, String)> {
    let jwks_url = format!("{}/.well-known/jwks.json", config.issuer_url);
    let req = Request::new(&jwks_url, Method::Get)
        .map_err(|err| (502, format!("failed to build JWKS request: {err}")))?;
    let mut resp = Fetch::Request(req)
        .send()
        .await
        .map_err(|err| (502, format!("failed to fetch JWKS: {err}")))?;
    if resp.status_code() != 200 {
        return Err((
            502,
            format!("JWKS endpoint returned HTTP {}", resp.status_code()),
        ));
    }
    let jwks_text = resp
        .text()
        .await
        .map_err(|err| (502, format!("failed to read JWKS body: {err}")))?;
    let jwks = Jwks::from_json(&jwks_text)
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
    let now_u64 = u64::try_from(now_seconds(ctx).max(0)).unwrap_or(0);
    let claims = verifier
        .verify_at(token, now_u64)
        .map_err(|err| (401, format!("JWT verification failed: {err}")))?;
    Ok(claims)
}

fn verify_tenant_claim(
    claims: &VerifiedClaims,
    expected_tenant_id: &str,
) -> std::result::Result<(), (u16, String)> {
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

fn verify_access_token_use(claims: &VerifiedClaims) -> std::result::Result<(), (u16, String)> {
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

fn secure_cookie_attr(config: &AppConfig) -> &'static str {
    if config.app_base_url.starts_with("https://") {
        "; Secure"
    } else {
        ""
    }
}

async fn handle_login(config: &AppConfig, ctx: &Ctx) -> Result<Response> {
    let state = random_url_safe(ctx, 24).map_err(worker::Error::RustError)?;
    let nonce = random_url_safe(ctx, 24).map_err(worker::Error::RustError)?;
    let code_verifier = random_url_safe(ctx, 32).map_err(worker::Error::RustError)?;
    let code_challenge = pkce_s256(&code_verifier);
    let exp = now_seconds(ctx) + TX_TTL_SECS;

    let tx = PendingOidcTx {
        state: state.clone(),
        code_verifier,
        nonce: nonce.clone(),
        exp,
    };
    let signed_cookie = sign_tx_cookie(&tx, &config.state_secret)
        .map_err(worker::Error::RustError)?;

    let redirect_uri = format!("{}/callback", config.app_base_url);
    let authorize_url = format!(
        "{}/oauth/authorize?response_type=code&client_id={}&redirect_uri={}&scope={}&state={}&nonce={}&code_challenge={}&code_challenge_method=S256&tenant_id={}",
        config.issuer_url,
        urlencoding::encode(&config.client_id),
        urlencoding::encode(&redirect_uri),
        urlencoding::encode("openid profile email"),
        urlencoding::encode(&state),
        urlencoding::encode(&nonce),
        urlencoding::encode(&code_challenge),
        urlencoding::encode(&config.tenant_id),
    );

    let secure = secure_cookie_attr(config);
    let headers = Headers::new();
    headers.set("Location", &authorize_url)?;
    headers.set(
        "Set-Cookie",
        &format!("{OIDC_TX_COOKIE}={signed_cookie}; Path=/; HttpOnly; SameSite=Lax; Max-Age={TX_TTL_SECS}{secure}"),
    )?;
    headers.set("Cache-Control", "no-store")?;
    debug!(tenant_id = %config.tenant_id, "starting cross-origin OIDC PKCE login");
    Ok(Response::empty()?.with_status(302).with_headers(headers))
}

async fn handle_callback(config: &AppConfig, req: &Request, req_url: &Url, ctx: &Ctx) -> Result<Response> {
    let code = req_url
        .query_pairs()
        .find(|(k, _)| k == "code")
        .map(|(_, v)| v.into_owned())
        .filter(|s| !s.is_empty());
    let state = req_url
        .query_pairs()
        .find(|(k, _)| k == "state")
        .map(|(_, v)| v.into_owned())
        .filter(|s| !s.is_empty());

    let (Some(code), Some(state)) = (code, state) else {
        return json_response(
            &serde_json::json!({ "error": "invalid_request", "error_description": "Missing code or state parameter" }),
            400,
        );
    };

    let Some(raw_cookie) = extract_cookie(req, OIDC_TX_COOKIE) else {
        return json_response(
            &serde_json::json!({ "error": "invalid_state", "error_description": "Missing OIDC transaction cookie" }),
            400,
        );
    };
    let tx = match verify_tx_cookie(&raw_cookie, &config.state_secret, now_seconds(ctx)) {
        Ok(t) => t,
        Err(err) => {
            return json_response(
                &serde_json::json!({ "error": "invalid_state", "error_description": err }),
                400,
            );
        }
    };
    if !bool::from(tx.state.as_bytes().ct_eq(state.as_bytes())) {
        return json_response(
            &serde_json::json!({ "error": "invalid_state", "error_description": "OIDC state mismatch" }),
            400,
        );
    }

    let redirect_uri = format!("{}/callback", config.app_base_url);
    let form_body = format!(
        "grant_type=authorization_code&code={}&redirect_uri={}&client_id={}&code_verifier={}",
        urlencoding::encode(&code),
        urlencoding::encode(&redirect_uri),
        urlencoding::encode(&config.client_id),
        urlencoding::encode(&tx.code_verifier),
    );

    let token_headers = Headers::new();
    token_headers.set("Content-Type", "application/x-www-form-urlencoded")?;
    let mut init = RequestInit::new();
    init.with_method(Method::Post);
    init.with_headers(token_headers);
    init.with_body(Some(wasm_bindgen::JsValue::from_str(&form_body)));

    let token_url = format!("{}/oauth/token", config.issuer_url);
    let token_req = Request::new_with_init(&token_url, &init)?;
    let mut token_resp = Fetch::Request(token_req).send().await?;
    let token_status = token_resp.status_code();
    let token_body = token_resp.text().await.unwrap_or_default();
    if token_status != 200 {
        warn!(status = token_status, "OIDC token exchange rejected by issuer");
        return json_response(
            &serde_json::json!({
                "error": "token_exchange_failed",
                "issuer_status": token_status,
                "issuer_body": serde_json::from_str::<serde_json::Value>(&token_body)
                    .unwrap_or(serde_json::Value::String(token_body)),
            }),
            400,
        );
    }

    let tokens: TokenExchangeResponse = match serde_json::from_str(&token_body) {
        Ok(t) => t,
        Err(err) => {
            return json_response(
                &serde_json::json!({ "error": "invalid_token_response", "error_description": err.to_string() }),
                502,
            );
        }
    };

    // Cryptographically verify id_token and access_token against issuer JWKS.
    let id_claims = match fetch_and_verify_jwt(config, &tokens.id_token, ctx).await {
        Ok(c) => c,
        Err((status, msg)) => {
            return json_response(
                &serde_json::json!({ "error": "id_token_invalid", "error_description": msg }),
                status,
            );
        }
    };
    if !id_claims.verify_nonce(&tx.nonce) {
        return json_response(
            &serde_json::json!({ "error": "invalid_nonce", "error_description": "OIDC nonce mismatch" }),
            401,
        );
    }
    if let Err((status, msg)) = verify_tenant_claim(&id_claims, &config.tenant_id) {
        return json_response(
            &serde_json::json!({ "error": "tenant_mismatch", "error_description": msg }),
            status,
        );
    }

    let access_claims = match fetch_and_verify_jwt(config, &tokens.access_token, ctx).await {
        Ok(c) => c,
        Err((status, msg)) => {
            return json_response(
                &serde_json::json!({ "error": "access_token_invalid", "error_description": msg }),
                status,
            );
        }
    };
    if let Err((status, msg)) = verify_access_token_use(&access_claims) {
        return json_response(
            &serde_json::json!({ "error": "access_token_invalid", "error_description": msg }),
            status,
        );
    }
    if let Err((status, msg)) = verify_tenant_claim(&access_claims, &config.tenant_id) {
        return json_response(
            &serde_json::json!({ "error": "tenant_mismatch", "error_description": msg }),
            status,
        );
    }

    info!(
        tenant_id = %config.tenant_id,
        subject = %access_claims.sub,
        "verified OIDC callback tokens against issuer JWKS"
    );

    let secure = secure_cookie_attr(config);
    let headers = Headers::new();
    headers.set("Content-Type", "application/json")?;
    headers.append(
        "Set-Cookie",
        &format!("{OIDC_TX_COOKIE}=; Path=/; HttpOnly; SameSite=Lax; Max-Age=0{secure}"),
    )?;
    headers.append(
        "Set-Cookie",
        &format!(
            "{SESSION_COOKIE}={}; Path=/; HttpOnly; SameSite=Lax; Max-Age={}{secure}",
            tokens.access_token,
            tokens.expires_in.max(60)
        ),
    )?;

    let body = serde_json::json!({
        "authenticated": true,
        "tenant_id": config.tenant_id,
        "tenant_name": config.tenant_name,
        "sub": access_claims.sub,
        "email": access_claims.custom.get("email"),
        "roles": access_claims.custom.get("roles"),
        "token_type": tokens.token_type,
        "scope": tokens.scope,
        "access_token": tokens.access_token,
        "id_token": tokens.id_token,
    });
    Ok(Response::ok(body.to_string())?
        .with_status(200)
        .with_headers(headers))
}

async fn handle_protected_tenant_data(
    config: &AppConfig,
    req: &Request,
    ctx: &Ctx,
) -> Result<Response> {
    let token = extract_bearer(req).or_else(|| extract_cookie(req, SESSION_COOKIE));
    let Some(token) = token else {
        return json_response(
            &serde_json::json!({ "error": "unauthorized", "error_description": "Missing bearer token or session cookie" }),
            401,
        );
    };

    let claims = match fetch_and_verify_jwt(config, &token, ctx).await {
        Ok(c) => c,
        Err((status, msg)) => {
            return json_response(
                &serde_json::json!({ "error": "invalid_token", "error_description": msg }),
                status,
            );
        }
    };

    if let Err((status, msg)) = verify_access_token_use(&claims) {
        return json_response(
            &serde_json::json!({ "error": "invalid_token", "error_description": msg }),
            status,
        );
    }

    if let Err((status, msg)) = verify_tenant_claim(&claims, &config.tenant_id) {
        return json_response(
            &serde_json::json!({ "error": "access_denied", "error_description": msg }),
            status,
        );
    }

    json_response(
        &serde_json::json!({
            "tenant_id": config.tenant_id,
            "tenant_name": config.tenant_name,
            "subject": claims.sub,
            "email": claims.custom.get("email"),
            "roles": claims.custom.get("roles"),
            "secret_workspace_records": ["invoice-2026-001", "roadmap-q4"],
        }),
        200,
    )
}

/// Independent Tenant Product Worker HTTP entry point.
#[event(fetch)]
#[instrument(skip_all)]
async fn fetch(req: Request, env: Env, _ctx: Context) -> Result<Response> {
    console_error_panic_hook::set_once();

    let req_url = Url::parse(req.url()?.as_str())
        .map_err(|err| worker::Error::RustError(format!("invalid URL: {err}")))?;
    let path = req_url.path().to_string();
    let method = req.method().to_string();

    let ctx = match Ctx::try_host() {
        Ok(c) => c,
        Err(err) => {
            return json_response(
                &serde_json::json!({ "error": "server_error", "error_description": err.to_string() }),
                500,
            );
        }
    };

    let config = match load_config(&env, &req_url) {
        Ok(c) => c,
        Err(err) => {
            return json_response(
                &serde_json::json!({ "error": "service_unavailable", "error_description": err }),
                503,
            );
        }
    };

    if method == "GET" && path == "/health" {
        return json_response(
            &serde_json::json!({
                "status": "ok",
                "app": "acme-app",
                "zero_platform_bindings": true,
                "tenant_id": config.tenant_id,
                "issuer_url": config.issuer_url,
            }),
            200,
        );
    }

    if method == "GET" && path == "/login" {
        return handle_login(&config, &ctx).await;
    }

    if method == "GET" && path == "/callback" {
        return handle_callback(&config, &req, &req_url, &ctx).await;
    }

    if method == "GET" && path == "/api/tenant/data" {
        return handle_protected_tenant_data(&config, &req, &ctx).await;
    }

    json_response(
        &serde_json::json!({
            "error": "not_found",
            "error_description": format!("Unknown tenant app route: {path}"),
        }),
        404,
    )
}
