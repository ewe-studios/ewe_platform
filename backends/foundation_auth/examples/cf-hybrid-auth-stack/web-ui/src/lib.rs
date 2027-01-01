//! Zero-database Web UI Cloudflare Worker (Worker 2 of the hybrid auth stack).
//!
//! This Worker has zero Cloudflare D1, Durable Object, or email bindings.
//! It serves `/setup`, `/login`, `/register`, and `/dashboard`, performs a
//! scanner-safe `302` redirect on `GET /auth/v1/magic-link/verify`, and calls
//! Worker 1 (`auth-core`) over the `AUTH_CORE` Service Binding with an optional
//! `AUTH_CORE_URL` HTTP fallback.

#![cfg(target_family = "wasm")]

use tracing::{debug, error, instrument};
use url::Url;
use worker::{event, Context, Env, Fetch, Headers, Method, Request, RequestInit, Response, Result};

const SETUP_HTML: &str = include_str!("../templates/setup.html");
const LOGIN_HTML: &str = include_str!("../templates/login.html");
const REGISTER_HTML: &str = include_str!("../templates/register.html");
const DASHBOARD_HTML: &str = include_str!("../templates/dashboard.html");

fn html_response(html: &str, status: u16) -> Result<Response> {
    let headers = Headers::new();
    headers.set("Content-Type", "text/html; charset=utf-8")?;
    headers.set("Cache-Control", "no-store")?;
    Ok(Response::ok(html)?.with_status(status).with_headers(headers))
}

fn json_response(body: &serde_json::Value, status: u16) -> Result<Response> {
    let headers = Headers::new();
    headers.set("Content-Type", "application/json")?;
    let serialized = serde_json::to_string(body).unwrap_or_else(|_| "{}".to_string());
    Ok(Response::ok(serialized)?
        .with_status(status)
        .with_headers(headers))
}

fn redirect_response(location: &str) -> Result<Response> {
    let headers = Headers::new();
    headers.set("Location", location)?;
    headers.set("Cache-Control", "no-store")?;
    Ok(Response::empty()?.with_status(302).with_headers(headers))
}

fn parse_method(method: &str) -> Method {
    match method {
        "HEAD" => Method::Head,
        "POST" => Method::Post,
        "PUT" => Method::Put,
        "DELETE" => Method::Delete,
        "PATCH" => Method::Patch,
        "OPTIONS" => Method::Options,
        _ => Method::Get,
    }
}

fn env_string(env: &Env, name: &str) -> Option<String> {
    env.var(name)
        .ok()
        .map(|v| v.to_string())
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
}

/// Forward one request to Worker 1 over `AUTH_CORE` Service Binding or `AUTH_CORE_URL`.
#[instrument(skip(env, headers, body))]
async fn call_auth_core(
    env: &Env,
    method: &str,
    path_and_query: &str,
    headers: &Headers,
    body: Option<Vec<u8>>,
) -> Result<Response> {
    let fwd_headers = Headers::new();
    for header_name in [
        "Cookie",
        "Authorization",
        "Content-Type",
        "Accept",
        "Origin",
        "Referer",
        "Sec-Fetch-Site",
        "X-CSRF-Token",
        "X-Requested-With",
    ] {
        if let Ok(Some(val)) = headers.get(header_name) {
            fwd_headers.set(header_name, &val)?;
        }
    }

    let mut init = RequestInit::new();
    init.with_method(parse_method(method));
    init.with_headers(fwd_headers);
    if let Some(bytes) = body {
        if !bytes.is_empty() {
            let text = String::from_utf8_lossy(&bytes).into_owned();
            init.with_body(Some(wasm_bindgen::JsValue::from_str(&text)));
        }
    }

    if let Ok(service) = env.service("AUTH_CORE") {
        debug!(path = %path_and_query, "calling auth-core over AUTH_CORE service binding");
        let target = format!("https://auth-core.internal{path_and_query}");
        let req = Request::new_with_init(&target, &init)?;
        let http_resp = service.fetch_request(req).await?;
        let resp: Response = http_resp.try_into()?;
        return Ok(resp);
    }

    if let Some(base_url) = env_string(env, "AUTH_CORE_URL") {
        debug!(path = %path_and_query, "calling auth-core over AUTH_CORE_URL HTTP fallback");
        let trimmed = base_url.trim_end_matches('/');
        let target = format!("{trimmed}{path_and_query}");
        let req = Request::new_with_init(&target, &init)?;
        return Fetch::Request(req).send().await;
    }

    error!("neither AUTH_CORE service binding nor AUTH_CORE_URL is configured");
    json_response(
        &serde_json::json!({
            "error": "service_unavailable",
            "error_description": "AUTH_CORE service binding or AUTH_CORE_URL is required.",
        }),
        503,
    )
}

async fn check_owner_bootstrapped(env: &Env, req_headers: &Headers) -> std::result::Result<bool, String> {
    let mut resp = call_auth_core(env, "GET", "/setup", req_headers, None)
        .await
        .map_err(|err| format!("auth-core /setup call failed: {err}"))?;
    if resp.status_code() != 200 {
        return Err(format!("auth-core /setup returned HTTP {}", resp.status_code()));
    }
    let body: serde_json::Value = resp
        .json()
        .await
        .map_err(|err| format!("auth-core /setup JSON parse failed: {err}"))?;
    Ok(body
        .get("owner_bootstrapped")
        .and_then(serde_json::Value::as_bool)
        .unwrap_or(false))
}

async fn check_authenticated(env: &Env, req_headers: &Headers) -> bool {
    let Ok(resp) = call_auth_core(env, "GET", "/api/auth/me", req_headers, None).await else {
        return false;
    };
    resp.status_code() == 200
}

/// Zero-DB Web UI Cloudflare Worker HTTP entry point.
#[event(fetch)]
#[instrument(skip_all)]
async fn fetch(mut req: Request, env: Env, _ctx: Context) -> Result<Response> {
    console_error_panic_hook::set_once();

    let req_url = Url::parse(req.url()?.as_str())
        .map_err(|err| worker::Error::RustError(format!("invalid URL: {err}")))?;
    let path = req_url.path().to_string();
    let method = req.method().to_string();
    let path_and_query = match req_url.query() {
        Some(q) if !q.is_empty() => format!("{path}?{q}"),
        _ => path.clone(),
    };

    if method == "GET" && path == "/ui/health" {
        return json_response(
            &serde_json::json!({
                "status": "ok",
                "service": "web-ui",
                "zero_db": true,
            }),
            200,
        );
    }

    // Scanner-safe GET magic-link redirect: never consumes the token on GET.
    if method == "GET" && path == "/auth/v1/magic-link/verify" {
        if let Some(raw_token) = req_url
            .query_pairs()
            .find(|(k, _)| k == "token")
            .map(|(_, v)| v.into_owned())
            .filter(|t| !t.trim().is_empty())
        {
            let has_owner = match check_owner_bootstrapped(&env, req.headers()).await {
                Ok(flag) => flag,
                Err(err) => {
                    return json_response(
                        &serde_json::json!({
                            "error": "service_unavailable",
                            "error_description": err,
                        }),
                        503,
                    );
                }
            };
            let target_path = if has_owner { "/login" } else { "/setup" };
            let encoded = urlencoding::encode(&raw_token);
            return redirect_response(&format!("{target_path}?magic_token={encoded}"));
        }
    }

    // HTML UI routes backed by Auth Core state checks over Service Binding.
    if method == "GET" && matches!(path.as_str(), "/" | "/setup" | "/login" | "/register" | "/dashboard") {
        let has_owner = match check_owner_bootstrapped(&env, req.headers()).await {
            Ok(flag) => flag,
            Err(err) => {
                return json_response(
                    &serde_json::json!({
                        "error": "service_unavailable",
                        "error_description": err,
                    }),
                    503,
                );
            }
        };

        if !has_owner {
            return if path == "/setup" {
                html_response(SETUP_HTML, 200)
            } else {
                redirect_response("/setup")
            };
        }

        if path == "/setup" || path == "/" {
            return if check_authenticated(&env, req.headers()).await {
                redirect_response("/dashboard")
            } else {
                redirect_response("/login")
            };
        }
        if path == "/login" {
            return html_response(LOGIN_HTML, 200);
        }
        if path == "/register" {
            return html_response(REGISTER_HTML, 200);
        }
        if path == "/dashboard" {
            return if check_authenticated(&env, req.headers()).await {
                html_response(DASHBOARD_HTML, 200)
            } else {
                redirect_response("/login")
            };
        }
    }

    // Proxy API, OIDC, and health traffic to Auth Core.
    if path.starts_with("/auth/v1/")
        || path.starts_with("/api/")
        || path.starts_with("/oauth/")
        || path.starts_with("/.well-known/")
        || path == "/health"
    {
        let body = if matches!(method.as_str(), "GET" | "HEAD") {
            None
        } else {
            Some(req.bytes().await?)
        };
        return call_auth_core(&env, &method, &path_and_query, req.headers(), body).await;
    }

    json_response(
        &serde_json::json!({
            "error": "not_found",
            "error_description": format!("Unknown Web UI route: {path}"),
        }),
        404,
    )
}
