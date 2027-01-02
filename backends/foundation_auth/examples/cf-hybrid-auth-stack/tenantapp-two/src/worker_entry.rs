//! Cloudflare Worker fetch entry point for TenantApp Two.

use std::cell::RefCell;

use foundation_context::Ctx;
use serde_json::json;
use tracing::{debug, info, instrument, warn};
use url::Url;
use worker::{event, Context, Env, Fetch, Headers, Method, Request, RequestInit, Response, Result};

use crate::app::{
    authenticate_api_token, current_time_secs, dispatch_api_route, dispatch_public_route,
    extract_access_token, finalize_callback, finalize_popup_callback, handle_embed_home,
    handle_embed_session_verify, handle_sign_in_methods_unavailable, json_response,
    prepare_callback, HttpResponseData,
};
use crate::config::AppConfig;
use crate::local_authz::LocalAuthzStore;
use crate::oidc::{build_token_exchange_body, TokenExchangeResponse};

thread_local! {
    static LOCAL_STORE: RefCell<Option<(String, LocalAuthzStore)>> = const { RefCell::new(None) };
}

fn env_string(env: &Env, name: &str) -> Option<String> {
    env.secret(name)
        .ok()
        .map(|v| v.to_string())
        .or_else(|| env.var(name).ok().map(|v| v.to_string()))
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
}

fn to_worker_response(data: HttpResponseData) -> Result<Response> {
    let headers = Headers::new();
    for (k, v) in &data.headers {
        headers.append(k, v)?;
    }
    if matches!(data.status, 301 | 302 | 303 | 307 | 308) {
        return Ok(Response::empty()?
            .with_status(data.status)
            .with_headers(headers));
    }
    Ok(Response::ok(data.body)?
        .with_status(data.status)
        .with_headers(headers))
}

fn with_store<R>(
    config: &AppConfig,
    f: impl FnOnce(&mut LocalAuthzStore) -> R,
) -> std::result::Result<R, String> {
    let fingerprint = config.seed_fingerprint();
    LOCAL_STORE.with(|slot| {
        let mut guard = slot.borrow_mut();
        let needs_init = guard
            .as_ref()
            .is_none_or(|(existing_fp, _)| existing_fp != &fingerprint);
        if needs_init {
            let store = LocalAuthzStore::from_config(config)
                .map_err(|err| format!("local authz init failed: {}", err.message()))?;
            *guard = Some((fingerprint, store));
        }
        let (_, store) = guard.as_mut().expect("store initialized");
        Ok(f(store))
    })
}

async fn fetch_jwks(config: &AppConfig) -> std::result::Result<String, (u16, String)> {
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
    resp.text()
        .await
        .map_err(|err| (502, format!("failed to read JWKS body: {err}")))
}

async fn fetch_sign_in_methods(config: &AppConfig) -> HttpResponseData {
    let url = format!(
        "{}/api/auth/sign-in-methods?tenant={}&client_id={}",
        config.issuer_url,
        urlencoding::encode(&config.tenant_id),
        urlencoding::encode(&config.client_id),
    );
    let Ok(req) = Request::new(&url, Method::Get) else {
        return handle_sign_in_methods_unavailable(config, None);
    };
    let Ok(mut resp) = Fetch::Request(req).send().await else {
        return handle_sign_in_methods_unavailable(config, None);
    };
    let status = resp.status_code();
    if status == 200 {
        if let Ok(body) = resp.text().await {
            if let Ok(parsed) = serde_json::from_str::<serde_json::Value>(&body) {
                return json_response(&parsed, 200);
            }
        }
    }
    handle_sign_in_methods_unavailable(config, Some(status))
}

async fn exchange_code(
    config: &AppConfig,
    code: &str,
    code_verifier: &str,
    redirect_uri: &str,
) -> std::result::Result<TokenExchangeResponse, HttpResponseData> {
    let form_body = build_token_exchange_body(config, code, code_verifier, redirect_uri);
    let token_headers = Headers::new();
    token_headers
        .set("Content-Type", "application/x-www-form-urlencoded")
        .map_err(|err| {
            json_response(
                &json!({ "error": "server_error", "error_description": err.to_string() }),
                500,
            )
        })?;
    let mut init = RequestInit::new();
    init.with_method(Method::Post);
    init.with_headers(token_headers);
    init.with_body(Some(wasm_bindgen::JsValue::from_str(&form_body)));

    let token_url = format!("{}/oauth/token", config.issuer_url);
    let token_req = Request::new_with_init(&token_url, &init).map_err(|err| {
        json_response(
            &json!({ "error": "server_error", "error_description": err.to_string() }),
            500,
        )
    })?;
    let mut token_resp = Fetch::Request(token_req).send().await.map_err(|err| {
        json_response(
            &json!({ "error": "bad_gateway", "error_description": err.to_string() }),
            502,
        )
    })?;
    let token_status = token_resp.status_code();
    let token_body = token_resp.text().await.unwrap_or_default();
    if token_status != 200 {
        warn!(status = token_status, "OIDC token exchange rejected by issuer");
        return Err(json_response(
            &json!({
                "error": "token_exchange_failed",
                "issuer_status": token_status,
                "issuer_body": serde_json::from_str::<serde_json::Value>(&token_body)
                    .unwrap_or(serde_json::Value::String(token_body)),
            }),
            400,
        ));
    }
    serde_json::from_str::<TokenExchangeResponse>(&token_body).map_err(|err| {
        json_response(
            &json!({ "error": "invalid_token_response", "error_description": err.to_string() }),
            502,
        )
    })
}

/// Independent TenantApp Two Worker HTTP entry point.
#[event(fetch)]
#[instrument(skip_all)]
async fn fetch(mut req: Request, env: Env, _ctx: Context) -> Result<Response> {
    console_error_panic_hook::set_once();

    let req_url = Url::parse(req.url()?.as_str())
        .map_err(|err| worker::Error::RustError(format!("invalid URL: {err}")))?;
    let path = req_url.path().to_string();
    let method = req.method().to_string();

    let ctx = match Ctx::try_host() {
        Ok(c) => c,
        Err(err) => {
            return to_worker_response(json_response(
                &json!({ "error": "server_error", "error_description": err.to_string() }),
                500,
            ));
        }
    };

    let config = match AppConfig::load_with(&req_url, |name| env_string(&env, name)) {
        Ok(c) => c,
        Err(err) => {
            return to_worker_response(json_response(
                &json!({ "error": "service_unavailable", "error_description": err }),
                503,
            ));
        }
    };

    let body_bytes = if matches!(method.as_str(), "GET" | "HEAD" | "DELETE") {
        Vec::new()
    } else {
        req.bytes().await.unwrap_or_default()
    };

    if let Some(resp) = dispatch_public_route(&config, &method, &path, &req_url, &body_bytes, &ctx) {
        debug!(path = %path, "served public TenantApp Two route");
        return to_worker_response(resp);
    }

    let cookie_header = req.headers().get("Cookie").ok().flatten();
    let auth_header = req.headers().get("Authorization").ok().flatten();
    let accept_header = req.headers().get("Accept").ok().flatten();
    let now_secs = current_time_secs(&ctx);

    if method == "GET" && (path == "/" || path == "/login") {
        let token = extract_access_token(auth_header.as_deref(), cookie_header.as_deref());
        let claims = match token {
            Some(tok) => match fetch_jwks(&config).await {
                Ok(jwks) => authenticate_api_token(&config, &jwks, Some(&tok), now_secs).ok(),
                Err(_) => None,
            },
            None => None,
        };
        let resp = match with_store(&config, |store| {
            handle_embed_home(&config, store, claims.as_ref())
        }) {
            Ok(data) => data,
            Err(err) => json_response(
                &json!({ "error": "service_unavailable", "error_description": err }),
                503,
            ),
        };
        return to_worker_response(resp);
    }

    if method == "GET" && path == "/api/embed/sign-in-methods" {
        return to_worker_response(fetch_sign_in_methods(&config).await);
    }

    if method == "POST" && path == "/api/embed/session/verify" {
        let jwks = match fetch_jwks(&config).await {
            Ok(j) => j,
            Err((status, msg)) => {
                return to_worker_response(json_response(
                    &json!({ "error": "jwks_unavailable", "error_description": msg }),
                    status,
                ));
            }
        };
        let resp = match with_store(&config, |store| {
            handle_embed_session_verify(
                &config,
                store,
                &jwks,
                cookie_header.as_deref(),
                &body_bytes,
                now_secs,
            )
        }) {
            Ok(data) => data,
            Err(err) => json_response(
                &json!({ "error": "service_unavailable", "error_description": err }),
                503,
            ),
        };
        return to_worker_response(resp);
    }

    if method == "GET" && (path == "/callback" || path == "/popup-callback") {
        let (code, tx) = match prepare_callback(&config, &req_url, cookie_header.as_deref(), now_secs)
        {
            Ok(pair) => pair,
            Err(resp) => return to_worker_response(resp),
        };
        let redirect_uri = if path == "/popup-callback" {
            config.popup_callback_url()
        } else {
            config.callback_url()
        };
        let tokens = match exchange_code(&config, &code, &tx.code_verifier, &redirect_uri).await {
            Ok(t) => t,
            Err(resp) => return to_worker_response(resp),
        };
        let jwks = match fetch_jwks(&config).await {
            Ok(j) => j,
            Err((status, msg)) => {
                return to_worker_response(json_response(
                    &json!({ "error": "jwks_unavailable", "error_description": msg }),
                    status,
                ));
            }
        };
        let resp = if path == "/popup-callback" {
            finalize_popup_callback(&config, &jwks, &tokens, &tx, now_secs)
        } else {
            match with_store(&config, |store| {
                finalize_callback(
                    &config,
                    store,
                    &jwks,
                    &tokens,
                    &tx,
                    accept_header.as_deref(),
                    now_secs,
                )
            }) {
                Ok(data) => data,
                Err(err) => json_response(
                    &json!({ "error": "service_unavailable", "error_description": err }),
                    503,
                ),
            }
        };
        info!(tenant_id = %config.tenant_id, path = %path, status = resp.status, "completed TenantApp Two OIDC callback");
        return to_worker_response(resp);
    }

    if path.starts_with("/api/") {
        let token = extract_access_token(auth_header.as_deref(), cookie_header.as_deref());
        let jwks = match fetch_jwks(&config).await {
            Ok(j) => j,
            Err((status, msg)) => {
                return to_worker_response(json_response(
                    &json!({ "error": "invalid_token", "error_description": msg }),
                    status,
                ));
            }
        };
        let claims = match authenticate_api_token(&config, &jwks, token.as_deref(), now_secs) {
            Ok(c) => c,
            Err(resp) => return to_worker_response(resp),
        };
        let resp = match with_store(&config, |store| {
            dispatch_api_route(&config, store, &method, &path, &body_bytes, &claims)
        }) {
            Ok(data) => data,
            Err(err) => json_response(
                &json!({ "error": "service_unavailable", "error_description": err }),
                503,
            ),
        };
        return to_worker_response(resp);
    }

    to_worker_response(json_response(
        &json!({
            "error": "not_found",
            "error_description": format!("Unknown tenant app route: {path}"),
        }),
        404,
    ))
}
