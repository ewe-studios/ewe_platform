//! Cloudflare Worker fetch entry point for TenantApp Two.

use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, Ordering};

use foundation_context::Ctx;
use serde::Deserialize;
use serde_json::json;
use tracing::{debug, info, instrument, warn};
use url::Url;
use worker::{
    durable_object, event, Context, DurableObject, Env, Fetch, Headers, Method, Request,
    RequestInit, Response, Result, SqlStorageValue, State,
};

use crate::app::{
    authenticate_api_token, authorize_vault_request, current_time_secs, dispatch_api_route,
    dispatch_public_route, extract_access_token, finalize_callback, finalize_popup_callback,
    handle_embed_home, handle_embed_session_verify, handle_sign_in_methods_unavailable,
    is_vault_route, json_response, prepare_callback, HttpResponseData,
};
use crate::config::AppConfig;
use crate::local_authz::LocalAuthzStore;
use crate::local_vault::{
    derive_vault_key, normalize_vault_key, seal_secret_value, validate_category,
    validate_secret_value, LocalVaultLimits, UpsertVaultSecretRequest, VaultSealedRecord,
    VaultSecretMetadata, APP_VAULT_BINDING, APP_VAULT_DISPLAY_NAME, APP_VAULT_INSTANCE,
    CREATE_APP_VAULT_TABLE_SQL, DEFAULT_MAX_CATEGORY_LEN, DEFAULT_MAX_KEY_LEN, DEFAULT_MAX_SECRETS,
    DEFAULT_MAX_SECRET_VALUE_BYTES, MASKED_SECRET_VALUE,
};
use crate::oidc::{build_token_exchange_body, TokenExchangeResponse};

#[derive(Deserialize)]
struct VaultMetaRow {
    key: String,
    category: String,
    updated_at_secs: i64,
    status: String,
    version: u32,
}

#[derive(Deserialize)]
struct CountRow {
    total: i64,
}

fn vault_limits_from_env(env: &Env) -> LocalVaultLimits {
    let parse = |name: &str, default: usize| {
        env_string(env, name)
            .and_then(|v| v.parse::<usize>().ok())
            .filter(|n| *n > 0)
            .unwrap_or(default)
    };
    LocalVaultLimits {
        max_secrets: parse("VAULT_MAX_SECRETS", DEFAULT_MAX_SECRETS),
        max_secret_value_bytes: parse(
            "VAULT_MAX_SECRET_VALUE_BYTES",
            DEFAULT_MAX_SECRET_VALUE_BYTES,
        ),
        max_key_len: parse("VAULT_MAX_KEY_LEN", DEFAULT_MAX_KEY_LEN),
        max_category_len: parse("VAULT_MAX_CATEGORY_LEN", DEFAULT_MAX_CATEGORY_LEN),
    }
}

fn row_to_metadata(row: VaultMetaRow) -> VaultSecretMetadata {
    VaultSealedRecord {
        key: row.key,
        category: row.category,
        ciphertext_b64: String::new(),
        updated_at_secs: row.updated_at_secs,
        status: row.status,
        version: row.version,
    }
    .to_metadata()
}

/// Isolated SQLite-backed Durable Object vault owned exclusively by TenantApp Two.
#[durable_object]
pub struct TenantAppTwoVault {
    state: State,
    env: Env,
    schema_ready: AtomicBool,
}

impl TenantAppTwoVault {
    fn ensure_schema(&self) -> std::result::Result<(), String> {
        if !self.schema_ready.load(Ordering::Acquire) {
            self.state
                .storage()
                .sql()
                .exec(CREATE_APP_VAULT_TABLE_SQL, None)
                .map_err(|err| format!("vault schema init failed: {err}"))?;
            self.schema_ready.store(true, Ordering::Release);
        }
        Ok(())
    }
}

impl DurableObject for TenantAppTwoVault {
    fn new(state: State, env: Env) -> Self {
        console_error_panic_hook::set_once();
        Self {
            state,
            env,
            schema_ready: AtomicBool::new(false),
        }
    }

    async fn fetch(&self, mut req: Request) -> Result<Response> {
        if let Err(err) = self.ensure_schema() {
            return to_worker_response(json_response(
                &json!({ "error": "vault_error", "error_description": err }),
                500,
            ));
        }

        let req_url = Url::parse(req.url()?.as_str())
            .map_err(|err| worker::Error::RustError(format!("invalid vault URL: {err}")))?;
        let path = req_url.path().to_string();
        let method = req.method().to_string();
        let tenant_id = env_string(&self.env, "TENANT_ID").unwrap_or_else(|| "tenant-two".to_string());
        let limits = vault_limits_from_env(&self.env);
        let sql = self.state.storage().sql();

        if path == "/internal/vault" && method == "GET" {
            let cursor = sql
                .exec(
                    "SELECT key, category, updated_at_secs, status, version FROM app_vault_secrets ORDER BY key ASC",
                    None,
                )
                .map_err(|err| worker::Error::RustError(format!("vault read failed: {err}")))?;
            let rows: Vec<VaultMetaRow> = cursor.to_array()?;
            let secrets: Vec<VaultSecretMetadata> = rows.into_iter().map(row_to_metadata).collect();
            return to_worker_response(json_response(
                &json!({
                    "tenant_id": tenant_id,
                    "vault_name": APP_VAULT_DISPLAY_NAME,
                    "write_only": true,
                    "secrets": secrets,
                }),
                200,
            ));
        }

        if path == "/internal/vault" && method == "POST" {
            let ctx = match Ctx::try_host() {
                Ok(c) => c,
                Err(err) => {
                    return to_worker_response(json_response(
                        &json!({ "error": "vault_error", "error_description": err.to_string() }),
                        500,
                    ));
                }
            };
            let body = req.bytes().await.unwrap_or_default();
            let payload: UpsertVaultSecretRequest = match serde_json::from_slice(&body) {
                Ok(parsed) => parsed,
                Err(err) => {
                    return to_worker_response(json_response(
                        &json!({ "error": "invalid_request", "error_description": format!("Invalid JSON body: {err}") }),
                        400,
                    ));
                }
            };
            let key = match normalize_vault_key(&payload.key, &limits) {
                Ok(k) => k,
                Err(err) => {
                    let (status, code) = err.status_and_code();
                    return to_worker_response(json_response(
                        &json!({ "error": code, "error_description": err.message() }),
                        status,
                    ));
                }
            };
            let category = match validate_category(payload.category.as_deref(), &limits) {
                Ok(c) => c,
                Err(err) => {
                    let (status, code) = err.status_and_code();
                    return to_worker_response(json_response(
                        &json!({ "error": code, "error_description": err.message() }),
                        status,
                    ));
                }
            };
            let secret = match validate_secret_value(payload.value, &limits) {
                Ok(s) => s,
                Err(err) => {
                    let (status, code) = err.status_and_code();
                    return to_worker_response(json_response(
                        &json!({ "error": code, "error_description": err.message() }),
                        status,
                    ));
                }
            };
            let Some(key_material) = env_string(&self.env, "APP_VAULT_KEY")
                .or_else(|| env_string(&self.env, "APP_STATE_SECRET"))
            else {
                return to_worker_response(json_response(
                    &json!({ "error": "service_unavailable", "error_description": "APP_VAULT_KEY or APP_STATE_SECRET secret is required" }),
                    503,
                ));
            };

            let existing_rows: Vec<VaultMetaRow> = sql
                .exec(
                    "SELECT key, category, updated_at_secs, status, version FROM app_vault_secrets WHERE key = ?",
                    vec![SqlStorageValue::String(key.clone())],
                )?
                .to_array()?;
            let existing = existing_rows.into_iter().next();

            if existing.is_none() {
                let counts: Vec<CountRow> = sql
                    .exec("SELECT COUNT(*) AS total FROM app_vault_secrets", None)?
                    .to_array()?;
                let total = counts.first().map_or(0, |row| row.total);
                if usize::try_from(total.max(0)).unwrap_or(usize::MAX) >= limits.max_secrets {
                    return to_worker_response(json_response(
                        &json!({ "error": "conflict", "error_description": format!("app vault secret limit reached ({})", limits.max_secrets) }),
                        409,
                    ));
                }
            }

            let vault_key = derive_vault_key(&tenant_id, &key_material);
            let ciphertext_b64 = match seal_secret_value(&vault_key, &tenant_id, &key, &category, &secret, &ctx) {
                Ok(blob) => blob,
                Err(err) => {
                    let (status, code) = err.status_and_code();
                    return to_worker_response(json_response(
                        &json!({ "error": code, "error_description": err.message() }),
                        status,
                    ));
                }
            };
            let now_secs = current_time_secs(&ctx);
            let (status_label, version) = match existing {
                Some(row) => ("rotated", row.version.saturating_add(1)),
                None => ("active", 1),
            };
            sql.exec(
                "INSERT INTO app_vault_secrets (key, category, ciphertext_b64, updated_at_secs, status, version) \
                 VALUES (?, ?, ?, ?, ?, ?) \
                 ON CONFLICT(key) DO UPDATE SET \
                 category = excluded.category, \
                 ciphertext_b64 = excluded.ciphertext_b64, \
                 updated_at_secs = excluded.updated_at_secs, \
                 status = excluded.status, \
                 version = excluded.version",
                vec![
                    SqlStorageValue::String(key.clone()),
                    SqlStorageValue::String(category.clone()),
                    SqlStorageValue::String(ciphertext_b64),
                    SqlStorageValue::Integer(now_secs),
                    SqlStorageValue::String(status_label.to_string()),
                    SqlStorageValue::Integer(i64::from(version)),
                ],
            )?;
            let meta = row_to_metadata(VaultMetaRow {
                key,
                category,
                updated_at_secs: now_secs,
                status: status_label.to_string(),
                version,
            });
            return to_worker_response(json_response(
                &json!({
                    "vault_name": APP_VAULT_DISPLAY_NAME,
                    "write_only": true,
                    "masked_value": MASKED_SECRET_VALUE,
                    "secret": meta,
                }),
                200,
            ));
        }

        if let Some(raw_key) = path.strip_prefix("/internal/vault/") {
            if method == "DELETE" {
                let key = match normalize_vault_key(raw_key, &limits) {
                    Ok(k) => k,
                    Err(err) => {
                        let (status, code) = err.status_and_code();
                        return to_worker_response(json_response(
                            &json!({ "error": code, "error_description": err.message() }),
                            status,
                        ));
                    }
                };
                let rows: Vec<VaultMetaRow> = sql
                    .exec(
                        "SELECT key, category, updated_at_secs, status, version FROM app_vault_secrets WHERE key = ?",
                        vec![SqlStorageValue::String(key.clone())],
                    )?
                    .to_array()?;
                let Some(existing) = rows.into_iter().next() else {
                    return to_worker_response(json_response(
                        &json!({ "error": "not_found", "error_description": format!("secret '{key}' not found") }),
                        404,
                    ));
                };
                sql.exec(
                    "DELETE FROM app_vault_secrets WHERE key = ?",
                    vec![SqlStorageValue::String(key)],
                )?;
                return to_worker_response(json_response(
                    &json!({
                        "vault_name": APP_VAULT_DISPLAY_NAME,
                        "deleted": row_to_metadata(existing),
                    }),
                    200,
                ));
            }
            return to_worker_response(json_response(
                &json!({ "error": "method_not_allowed", "error_description": "HTTP method not allowed" }),
                405,
            ));
        }

        to_worker_response(json_response(
            &json!({ "error": "not_found", "error_description": "Unknown vault route" }),
            404,
        ))
    }
}

async fn forward_to_app_vault(
    env: &Env,
    method: &str,
    path: &str,
    body_bytes: &[u8],
) -> Result<Response> {
    let ns = match env.durable_object(APP_VAULT_BINDING) {
        Ok(ns) => ns,
        Err(err) => {
            return to_worker_response(json_response(
                &json!({
                    "error": "service_unavailable",
                    "error_description": format!("{APP_VAULT_BINDING} Durable Object binding missing: {err}"),
                }),
                503,
            ));
        }
    };
    let stub = ns.id_from_name(APP_VAULT_INSTANCE)?.get_stub()?;
    let internal_path = if path == "/api/local-admin/vault" {
        "/internal/vault".to_string()
    } else if let Some(key) = path.strip_prefix("/api/local-admin/vault/") {
        format!("/internal/vault/{key}")
    } else {
        "/internal/vault".to_string()
    };
    let headers = Headers::new();
    let mut init = RequestInit::new();
    match method {
        "GET" => {
            init.with_method(Method::Get);
        }
        "POST" => {
            headers.set("Content-Type", "application/json")?;
            init.with_method(Method::Post);
            let body_str = String::from_utf8_lossy(body_bytes).into_owned();
            init.with_body(Some(wasm_bindgen::JsValue::from_str(&body_str)));
        }
        "DELETE" => {
            init.with_method(Method::Delete);
        }
        _ => {
            return to_worker_response(json_response(
                &json!({ "error": "method_not_allowed", "error_description": "HTTP method not allowed" }),
                405,
            ));
        }
    }
    init.with_headers(headers);
    let req = Request::new_with_init(&format!("https://app-vault.internal{internal_path}"), &init)?;
    stub.fetch_with_request(req).await
}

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
        if is_vault_route(&path) {
            if body_bytes.len() > config.max_body_bytes {
                return to_worker_response(json_response(
                    &json!({
                        "error": "payload_too_large",
                        "error_description": format!("Request body exceeds {} bytes", config.max_body_bytes),
                    }),
                    413,
                ));
            }
            let auth_check = with_store(&config, |store| {
                authorize_vault_request(store, &claims, &method).map(|_| ())
            });
            match auth_check {
                Ok(Ok(())) => {
                    return forward_to_app_vault(&env, &method, &path, &body_bytes).await;
                }
                Ok(Err(resp)) => return to_worker_response(resp),
                Err(err) => {
                    return to_worker_response(json_response(
                        &json!({ "error": "service_unavailable", "error_description": err }),
                        503,
                    ));
                }
            }
        }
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
