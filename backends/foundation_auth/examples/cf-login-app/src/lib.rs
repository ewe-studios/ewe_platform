#![allow(clippy::pedantic)]
#![allow(clippy::missing_errors_doc)]
#![allow(clippy::missing_panics_doc)]

//! Cloudflare Workers login app demo.
//!
//! Uses `foundation_auth` types:
//! - `SessionManager<CredentialStorage>` for session management.
//! - `CredentialStorage` backed by `D1WasmStorage`.
//! - `foundation_auth::webauthn` for pure-Rust passkey registration and login.
//!
//! All async handlers call D1 JS Promises directly without valtron streams.

use std::sync::Arc;

use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use foundation_auth::{webauthn, CredentialStorage, Session, SessionConfig, SessionManager};
use foundation_context::Ctx;
use foundation_db::{
    core::errors::StorageResult,
    core::schema::{MigrationRunner, DB_CORE},
    core::storage_provider::{AsyncQueryStream, DataValue, SqlRow},
    D1WasmStorage, KeyValueStore, QueryStore, StorageBackend, StorageProvider,
};
use serde::{Deserialize, Serialize};
use url::Url;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;
use web_sys;

// ===========================================================================
// Signing key — change this to a random 32-byte value in production.
// ===========================================================================

const SIGNING_KEY: &[u8; 32] = b"CHANGE-ME-TO-32-RANDOM-BYTES!!!!";
const RP_NAME: &str = "CF Login App";
const DEFAULT_PASSKEY_NAME: &str = "Passkey";
const CHALLENGE_ID_BYTES: usize = 32;
const PASSKEY_REG_PREFIX: &str = "pk:reg:";
const PASSKEY_AUTH_PREFIX: &str = "pk:auth:";

// ===========================================================================
// Lazy app initialization — runs once on first request (async).
// ===========================================================================

struct D1MigrationStore<'a>(&'a D1WasmStorage);

#[async_trait::async_trait]
impl QueryStore for D1MigrationStore<'_> {
    async fn query(&self, sql: &str, params: &[DataValue]) -> StorageResult<AsyncQueryStream> {
        self.0.query(sql, params).await
    }

    async fn execute(&self, sql: &str, params: &[DataValue]) -> StorageResult<u64> {
        self.0.execute(sql, params).await
    }

    async fn execute_batch(&self, sql: &str) -> StorageResult<()> {
        let cleaned = sql
            .lines()
            .filter(|line| !line.trim_start().starts_with("--"))
            .collect::<Vec<_>>()
            .join("\n");
        self.0.execute_batch(&cleaned).await
    }
}

struct LazyApp {
    session_mgr: Arc<SessionManager<CredentialStorage>>,
    storage: Arc<D1WasmStorage>,
    ctx: Ctx,
}

static LAZY_APP: std::sync::OnceLock<Arc<LazyApp>> = std::sync::OnceLock::new();

async fn get_or_init_app(db: foundation_db::D1Database) -> Result<Arc<LazyApp>, String> {
    if let Some(app) = LAZY_APP.get() {
        return Ok(app.clone());
    }

    let db = Arc::new(db);
    let storage = Arc::new(D1WasmStorage::new(Arc::clone(&db), "app"));

    // Run migrations to create user and passkey tables.
    // Strip `--` comment lines because `D1WasmStorage::execute_batch` splits on `;` inside comments.
    let migration_store = D1MigrationStore(&storage);
    let runner = MigrationRunner::from_static(&DB_CORE);
    runner
        .run_async(&foundation_db::EmptyFs::new(), &migration_store)
        .await
        .map_err(|e| format!("migration failed: {e:?}"))?;

    // All SessionManager async calls go through StorageProvider to the D1 JS API.
    let provider = StorageProvider::new(StorageBackend::D1Wasm {
        db: Arc::clone(&db),
        table_prefix: "app".to_string(),
    })
    .await
    .map_err(|e| format!("storage provider init failed: {e:?}"))?;

    // Initialize the KV table that session and challenge storage use.
    provider
        .init_schema_async()
        .await
        .map_err(|e| format!("kv init failed: {e:?}"))?;

    let cred_storage = CredentialStorage::new(provider);

    // Build the host context once so ceremonies use injected clock and entropy.
    let ctx = Ctx::try_host().map_err(|e| format!("host context failed: {e:?}"))?;
    let session_mgr = SessionManager::new(cred_storage, Default::default(), SIGNING_KEY, ctx.clone())
        .map_err(|e| format!("session manager init failed: {e:?}"))?;

    let app = Arc::new(LazyApp {
        session_mgr: Arc::new(session_mgr),
        storage,
        ctx,
    });

    LAZY_APP
        .set(Arc::clone(&app))
        .map_err(|_| "concurrent init".to_string())?;
    Ok(app)
}

// ===========================================================================
// Passkey request and storage types
// ===========================================================================

#[derive(Debug, Deserialize)]
struct PasskeyRegisterStartRequest {
    email: String,
    #[serde(default)]
    name: Option<String>,
}

#[derive(Debug, Deserialize)]
struct PasskeyRegisterFinishRequest {
    challenge_id: String,
    credential: webauthn::RegistrationResponse,
}

#[derive(Debug, Deserialize)]
struct PasskeyLoginStartRequest {
    email: String,
}

#[derive(Debug, Deserialize)]
struct PasskeyLoginFinishRequest {
    challenge_id: String,
    credential: webauthn::AuthenticationResponse,
}

#[derive(Debug, Serialize, Deserialize)]
struct StoredPendingRegistration {
    user_id: String,
    email: String,
    passkey_name: String,
    pending: webauthn::PendingRegistration,
}

#[derive(Debug, Serialize, Deserialize)]
struct StoredPendingAuthentication {
    user_id: String,
    email: String,
    pending: webauthn::PendingAuthentication,
}

#[derive(Debug)]
struct PasskeyRecord {
    id: String,
    name: String,
    credential_id: Vec<u8>,
    credential_public_key: Vec<u8>,
    counter: u32,
    created_at: i64,
    last_used_at: Option<i64>,
}

// ===========================================================================
// Helpers
// ===========================================================================

fn extract_session_token_from_cookie(cookie_values: &[String]) -> Option<String> {
    let prefix = format!("{}=", SessionConfig::default().token_cookie_name);
    for cookie_str in cookie_values {
        for cookie in cookie_str.split(';') {
            let cookie = cookie.trim();
            if let Some(value) = cookie.strip_prefix(&prefix) {
                return Some(value.split(';').next()?.trim().to_string());
            }
        }
    }
    None
}

async fn authenticate_session(app: &LazyApp, req: &web_sys::Request) -> Option<Session> {
    let cookie_values = get_cookie_header(req)?;
    let token = extract_session_token_from_cookie(&[cookie_values])?;
    app.session_mgr.get_session(&token).await.ok().flatten()
}

fn redirect_response(location: &str, body: &str) -> web_sys::Response {
    let init = web_sys::ResponseInit::new();
    init.set_status(302);
    let headers = web_sys::Headers::new().unwrap();
    headers.set("Location", location).unwrap();
    init.set_headers(&headers);
    web_sys::Response::new_with_opt_str_and_init(Some(body), &init).unwrap()
}

fn html_response(body: &str, status: u16) -> web_sys::Response {
    let init = web_sys::ResponseInit::new();
    init.set_status(status);
    let headers = web_sys::Headers::new().unwrap();
    headers.set("Content-Type", "text/html; charset=utf-8").unwrap();
    init.set_headers(&headers);
    web_sys::Response::new_with_opt_str_and_init(Some(body), &init).unwrap()
}

fn error_response(msg: &str) -> web_sys::Response {
    let init = web_sys::ResponseInit::new();
    init.set_status(500);
    web_sys::Response::new_with_opt_str_and_init(Some(msg), &init).unwrap()
}

fn json_response(body: &serde_json::Value, status: u16) -> web_sys::Response {
    json_response_with_cookies(body, status, &[])
}

fn json_response_with_cookies(
    body: &serde_json::Value,
    status: u16,
    set_cookies: &[String],
) -> web_sys::Response {
    let init = web_sys::ResponseInit::new();
    init.set_status(status);
    let headers = web_sys::Headers::new().unwrap();
    headers.set("Content-Type", "application/json").unwrap();
    for cookie in set_cookies {
        headers.append("Set-Cookie", cookie).unwrap();
    }
    init.set_headers(&headers);
    let text = serde_json::to_string(body).unwrap();
    web_sys::Response::new_with_opt_str_and_init(Some(&text), &init).unwrap()
}

fn build_webauthn_config(req_url: &Url) -> Result<webauthn::WebAuthnConfig, String> {
    let rp_id = req_url
        .host_str()
        .ok_or_else(|| "request URL has no host".to_string())?;
    let origin = req_url.origin().ascii_serialization();
    let config = webauthn::WebAuthnConfig::new(rp_id, RP_NAME).with_origin(origin);
    config.validate().map_err(|e| e.to_string())?;
    Ok(config)
}

fn random_challenge_id(ctx: &Ctx) -> Result<String, String> {
    let env = ctx
        .require_env()
        .map_err(|e| format!("missing entropy context: {e}"))?;
    let mut bytes = [0u8; CHALLENGE_ID_BYTES];
    env.entropy()
        .fill(&mut bytes)
        .map_err(|e| format!("entropy fill failed: {e}"))?;
    Ok(URL_SAFE_NO_PAD.encode(bytes))
}

fn random_uuid(ctx: &Ctx) -> Result<String, String> {
    let env = ctx
        .require_env()
        .map_err(|e| format!("missing entropy context: {e}"))?;
    let id = env
        .entropy()
        .uuid_v4()
        .map_err(|e| format!("uuid generation failed: {e}"))?;
    Ok(id.to_string())
}

fn now_millis(ctx: &Ctx) -> i64 {
    ctx.clock()
        .wall_now()
        .duration_since(foundation_context::SystemTime::UNIX_EPOCH)
        .map(|d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX))
        .unwrap_or(0)
}

fn read_blob_column(row: &SqlRow, name: &str) -> Result<Vec<u8>, String> {
    if let Ok(bytes) = row.get_by_name::<Vec<u8>>(name) {
        return Ok(bytes);
    }
    // `D1WasmStorage` serializes JS `Array<number>` BLOB values as JSON text.
    let json = row
        .get_by_name::<String>(name)
        .map_err(|e| format!("missing blob column {name}: {e:?}"))?;
    serde_json::from_str::<Vec<u8>>(&json)
        .map_err(|e| format!("invalid blob column {name}: {e}"))
}

fn row_to_passkey(row: &SqlRow) -> Result<PasskeyRecord, String> {
    let id = row
        .get_by_name::<String>("id")
        .map_err(|e| format!("missing id column: {e:?}"))?;
    let name = row
        .get_by_name::<String>("name")
        .map_err(|e| format!("missing name column: {e:?}"))?;
    let credential_id = read_blob_column(row, "credential_id")?;
    let credential_public_key = read_blob_column(row, "credential_public_key")?;
    let raw_counter = row
        .get_by_name::<i64>("counter")
        .map_err(|e| format!("missing counter column: {e:?}"))?;
    let counter = u32::try_from(raw_counter)
        .map_err(|_| format!("counter value out of range: {raw_counter}"))?;
    let created_at = row
        .get_by_name::<i64>("created_at")
        .map_err(|e| format!("missing created_at column: {e:?}"))?;
    let last_used_at = row
        .get_by_name::<Option<i64>>("last_used_at")
        .map_err(|e| format!("invalid last_used_at column: {e:?}"))?;

    Ok(PasskeyRecord {
        id,
        name,
        credential_id,
        credential_public_key,
        counter,
        created_at,
        last_used_at,
    })
}

// ===========================================================================
// User and passkey database helpers (async — calls D1 JS API directly)
// ===========================================================================

async fn user_exists_async(storage: &D1WasmStorage, email: &str) -> Result<bool, String> {
    let rows = storage
        .query("SELECT 1 FROM users WHERE email = ?", &[DataValue::Text(email.to_string())])
        .await
        .map_err(|e| format!("query failed: {e:?}"))?
        .collect_all()
        .await
        .map_err(|e| format!("query failed: {e:?}"))?;
    Ok(!rows.is_empty())
}

async fn find_user_id_by_email(storage: &D1WasmStorage, email: &str) -> Result<Option<String>, String> {
    let rows = storage
        .query(
            "SELECT id FROM users WHERE email = ?",
            &[DataValue::Text(email.to_string())],
        )
        .await
        .map_err(|e| format!("query failed: {e:?}"))?
        .collect_all()
        .await
        .map_err(|e| format!("query failed: {e:?}"))?;
    for row in &rows {
        if let Ok(id) = row.get_by_name::<String>("id") {
            return Ok(Some(id));
        }
    }
    Ok(None)
}

async fn find_or_create_passkey_user(
    storage: &D1WasmStorage,
    ctx: &Ctx,
    email: &str,
) -> Result<String, String> {
    if let Some(id) = find_user_id_by_email(storage, email).await? {
        return Ok(id);
    }
    let id = random_uuid(ctx)?;
    storage
        .execute(
            "INSERT OR IGNORE INTO users (id, email, password_hash) VALUES (?, ?, ?)",
            &[
                DataValue::Text(id.clone()),
                DataValue::Text(email.to_string()),
                DataValue::Null,
            ],
        )
        .await
        .map_err(|e| format!("insert passkey user failed: {e:?}"))?;
    find_user_id_by_email(storage, email)
        .await?
        .ok_or_else(|| "failed to load created passkey user".to_string())
}

async fn create_user_async(
    storage: &D1WasmStorage,
    email: &str,
    password_hash: &str,
) -> Result<String, String> {
    let id = uuid::Uuid::new_v4().to_string();
    storage
        .execute(
            "INSERT INTO users (id, email, password_hash) VALUES (?, ?, ?)",
            &[
                DataValue::Text(id.clone()),
                DataValue::Text(email.to_string()),
                DataValue::Text(password_hash.to_string()),
            ],
        )
        .await
        .map_err(|e| format!("insert failed: {e:?}"))?;
    Ok(id)
}

async fn find_user_password_hash(
    storage: &D1WasmStorage,
    email: &str,
) -> Result<Option<String>, String> {
    let rows = storage
        .query(
            "SELECT password_hash FROM users WHERE email = ?",
            &[DataValue::Text(email.to_string())],
        )
        .await
        .map_err(|e| format!("query failed: {e:?}"))?
        .collect_all()
        .await
        .map_err(|e| format!("query failed: {e:?}"))?;
    for row in &rows {
        if let Ok(Some(hash)) = row.get_by_name::<Option<String>>("password_hash") {
            if !hash.is_empty() {
                return Ok(Some(hash));
            }
        }
    }
    Ok(None)
}

async fn list_passkeys_for_user(
    storage: &D1WasmStorage,
    user_id: &str,
) -> Result<Vec<PasskeyRecord>, String> {
    let rows = storage
        .query(
            "SELECT id, name, credential_id, credential_public_key, counter, created_at, last_used_at \
             FROM passkeys WHERE user_id = ? ORDER BY created_at DESC",
            &[DataValue::Text(user_id.to_string())],
        )
        .await
        .map_err(|e| format!("passkey query failed: {e:?}"))?
        .collect_all()
        .await
        .map_err(|e| format!("passkey query failed: {e:?}"))?;
    rows.iter().map(row_to_passkey).collect()
}

async fn find_passkey_for_user_by_credential_id(
    storage: &D1WasmStorage,
    user_id: &str,
    credential_id: &[u8],
) -> Result<Option<PasskeyRecord>, String> {
    let rows = storage
        .query(
            "SELECT id, name, credential_id, credential_public_key, counter, created_at, last_used_at \
             FROM passkeys WHERE user_id = ? AND credential_id = ?",
            &[
                DataValue::Text(user_id.to_string()),
                DataValue::Blob(credential_id.to_vec()),
            ],
        )
        .await
        .map_err(|e| format!("passkey lookup failed: {e:?}"))?
        .collect_all()
        .await
        .map_err(|e| format!("passkey lookup failed: {e:?}"))?;
    match rows.first() {
        Some(row) => row_to_passkey(row).map(Some),
        None => Ok(None),
    }
}

async fn insert_passkey(
    storage: &D1WasmStorage,
    id: &str,
    user_id: &str,
    name: &str,
    credential: &webauthn::RegisteredCredential,
    created_at_ms: i64,
) -> Result<(), String> {
    storage
        .execute(
            "INSERT INTO passkeys (id, user_id, name, credential_id, credential_public_key, counter, created_at, last_used_at) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
            &[
                DataValue::Text(id.to_string()),
                DataValue::Text(user_id.to_string()),
                DataValue::Text(name.to_string()),
                DataValue::Blob(credential.credential_id.clone()),
                DataValue::Blob(credential.public_key_cose.clone()),
                DataValue::Integer(i64::from(credential.sign_count)),
                DataValue::Integer(created_at_ms),
                DataValue::Null,
            ],
        )
        .await
        .map_err(|e| format!("insert passkey failed: {e:?}"))?;
    Ok(())
}

async fn update_passkey_usage(
    storage: &D1WasmStorage,
    passkey_id: &str,
    sign_count: u32,
    used_at_ms: i64,
) -> Result<(), String> {
    storage
        .execute(
            "UPDATE passkeys SET counter = ?, last_used_at = ? WHERE id = ?",
            &[
                DataValue::Integer(i64::from(sign_count)),
                DataValue::Integer(used_at_ms),
                DataValue::Text(passkey_id.to_string()),
            ],
        )
        .await
        .map_err(|e| format!("update passkey failed: {e:?}"))?;
    Ok(())
}

// ===========================================================================
// HTML Templates
// ===========================================================================

const REGISTER_HTML: &str = include_str!("../templates/register.html");
const LOGIN_HTML: &str = include_str!("../templates/login.html");
const DASHBOARD_HTML: &str = include_str!("../templates/dashboard.html");

fn render_register(error: Option<&str>) -> String {
    let env = minijinja::Environment::new();
    let tmpl = env.template_from_str(REGISTER_HTML).unwrap();
    let ctx = minijinja::context! { error => error.unwrap_or("") };
    tmpl.render(ctx).unwrap()
}

fn render_login(error: Option<&str>) -> String {
    let env = minijinja::Environment::new();
    let tmpl = env.template_from_str(LOGIN_HTML).unwrap();
    let ctx = minijinja::context! { error => error.unwrap_or("") };
    tmpl.render(ctx).unwrap()
}

fn render_dashboard(user: &str) -> String {
    let env = minijinja::Environment::new();
    let tmpl = env.template_from_str(DASHBOARD_HTML).unwrap();
    let ctx = minijinja::context! { user };
    tmpl.render(ctx).unwrap()
}

// ===========================================================================
// Request parsing helpers
// ===========================================================================

fn parse_credentials_from_body(body: &str) -> (String, String) {
    if let Ok(json) = serde_json::from_str::<serde_json::Value>(body) {
        return (
            json.get("email").and_then(|v| v.as_str()).unwrap_or("").to_string(),
            json.get("password").and_then(|v| v.as_str()).unwrap_or("").to_string(),
        );
    }
    let mut email = String::new();
    let mut password = String::new();
    for pair in body.split('&') {
        let mut kv = pair.splitn(2, '=');
        if let (Some(k), Some(v)) = (kv.next(), kv.next()) {
            let decoded = url_decode(v);
            match k {
                "email" => email = decoded,
                "password" => password = decoded,
                _ => {}
            }
        }
    }
    (email, password)
}

fn url_decode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut bytes = s.bytes();
    while let Some(b) = bytes.next() {
        if b == b'%' {
            let h = bytes.next().and_then(|c| (c as char).to_digit(16));
            let l = bytes.next().and_then(|c| (c as char).to_digit(16));
            if let (Some(h), Some(l)) = (h, l) {
                out.push((h * 16 + l) as u8 as char);
                continue;
            }
            out.push('%');
        } else if b == b'+' {
            out.push(' ');
        } else {
            out.push(b as char);
        }
    }
    out
}

fn get_cookie_header(req: &web_sys::Request) -> Option<String> {
    req.headers().get("Cookie").ok().flatten()
}

async fn read_body_text(req: &web_sys::Request) -> String {
    let text_promise = match req.text() {
        Ok(p) => p,
        Err(_) => return String::new(),
    };
    match JsFuture::from(text_promise).await {
        Ok(v) => v.as_string().unwrap_or_default(),
        Err(_) => String::new(),
    }
}

// ===========================================================================
// wasm_bindgen entry point
// ===========================================================================

#[wasm_bindgen]
pub async fn fetch(req: web_sys::Request, env: worker::Env) -> web_sys::Response {
    console_error_panic_hook::set_once();
    console_log::init_with_level(log::Level::Debug).ok();

    let d1_db = match env.d1("DB") {
        Ok(db) => db,
        Err(e) => {
            log::error!("D1 binding error: {:?}", e);
            return error_response("D1 binding error");
        }
    };
    let db: foundation_db::D1Database = d1_db.into();

    let app = match get_or_init_app(db).await {
        Ok(a) => a,
        Err(e) => {
            log::error!("App init failed: {:?}", e);
            return error_response(&format!("App init failed: {e}"));
        }
    };

    let req_url = match Url::parse(&req.url()) {
        Ok(url) => url,
        Err(e) => {
            log::error!("Invalid request URL: {:?}", e);
            return json_response(&serde_json::json!({ "error": "invalid request URL" }), 400);
        }
    };

    let path = req_url.path();
    let method = req.method();

    match (method.as_str(), path) {
        ("GET", "/") => handle_home(&app, &req),
        ("GET", "/register") => handle_get_register(),
        ("POST", "/register") => handle_post_register(&app, &req).await,
        ("GET", "/login") => handle_get_login(),
        ("POST", "/login") => handle_post_login(&app, &req).await,
        ("GET", "/dashboard") => handle_dashboard(&app, &req).await,
        ("POST", "/api/note") => handle_save_note(&app, &req).await,
        ("GET", "/api/note") => handle_get_note(&app, &req).await,
        ("POST", "/api/passkey/register/start") => {
            handle_passkey_register_start(&app, &req, &req_url).await
        }
        ("POST", "/api/passkey/register/finish") => {
            handle_passkey_register_finish(&app, &req, &req_url).await
        }
        ("POST", "/api/passkey/login/start") => {
            handle_passkey_login_start(&app, &req, &req_url).await
        }
        ("POST", "/api/passkey/login/finish") => {
            handle_passkey_login_finish(&app, &req, &req_url).await
        }
        ("GET", "/api/passkeys") => handle_list_passkeys(&app, &req).await,
        ("GET", "/logout") => handle_logout(&app, &req).await,
        _ => html_response("Not Found", 404),
    }
}

// ===========================================================================
// Passkey route handlers (async)
// ===========================================================================

async fn handle_passkey_register_start(
    app: &LazyApp,
    req: &web_sys::Request,
    req_url: &Url,
) -> web_sys::Response {
    let body_text = read_body_text(req).await;
    let payload: PasskeyRegisterStartRequest = match serde_json::from_str(&body_text) {
        Ok(p) => p,
        Err(e) => {
            return json_response(&serde_json::json!({ "error": format!("invalid JSON: {e}") }), 400);
        }
    };

    let email = payload.email.trim().to_string();
    if email.is_empty() {
        return json_response(&serde_json::json!({ "error": "email is required" }), 400);
    }

    let passkey_name = payload
        .name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(DEFAULT_PASSKEY_NAME)
        .to_string();

    let config = match build_webauthn_config(req_url) {
        Ok(c) => c,
        Err(e) => return json_response(&serde_json::json!({ "error": e }), 400),
    };

    // Production apps must authenticate before adding a passkey to an existing user.
    let user_id = match find_or_create_passkey_user(&app.storage, &app.ctx, &email).await {
        Ok(id) => id,
        Err(e) => {
            log::error!("Passkey user lookup failed: {}", e);
            return json_response(&serde_json::json!({ "error": e }), 500);
        }
    };

    let existing = match list_passkeys_for_user(&app.storage, &user_id).await {
        Ok(rows) => rows,
        Err(e) => {
            log::error!("Failed to list existing passkeys: {}", e);
            return json_response(&serde_json::json!({ "error": e }), 500);
        }
    };
    let exclude_ids: Vec<Vec<u8>> = existing.into_iter().map(|pk| pk.credential_id).collect();

    let user = webauthn::WebAuthnUser {
        id: user_id.as_bytes().to_vec(),
        name: email.clone(),
        display_name: email.clone(),
    };
    let (options, pending) = match webauthn::start_registration(&config, &user, &exclude_ids, &app.ctx) {
        Ok(result) => result,
        Err(e) => {
            log::error!("start_registration failed: {}", e);
            return json_response(&serde_json::json!({ "error": e.to_string() }), 400);
        }
    };

    let challenge_id = match random_challenge_id(&app.ctx) {
        Ok(id) => id,
        Err(e) => return json_response(&serde_json::json!({ "error": e }), 500),
    };

    let kv_key = format!("{PASSKEY_REG_PREFIX}{challenge_id}");
    let stored = StoredPendingRegistration {
        user_id,
        email,
        passkey_name,
        pending,
    };
    if let Err(e) = KeyValueStore::set(app.storage.as_ref(), &kv_key, stored).await {
        log::error!("Failed to store pending registration: {:?}", e);
        return json_response(&serde_json::json!({ "error": "failed to store challenge" }), 500);
    }

    json_response(
        &serde_json::json!({
            "challenge_id": challenge_id,
            "options": options,
        }),
        200,
    )
}

async fn handle_passkey_register_finish(
    app: &LazyApp,
    req: &web_sys::Request,
    req_url: &Url,
) -> web_sys::Response {
    let body_text = read_body_text(req).await;
    let payload: PasskeyRegisterFinishRequest = match serde_json::from_str(&body_text) {
        Ok(p) => p,
        Err(e) => {
            return json_response(&serde_json::json!({ "error": format!("invalid JSON: {e}") }), 400);
        }
    };

    let challenge_id = payload.challenge_id.trim();
    if challenge_id.is_empty() {
        return json_response(&serde_json::json!({ "error": "challenge_id is required" }), 400);
    }

    // Consume the challenge atomically before verification to stop replays.
    let kv_key = format!("{PASSKEY_REG_PREFIX}{challenge_id}");
    let stored_pending = match KeyValueStore::take::<StoredPendingRegistration>(
        app.storage.as_ref(),
        &kv_key,
    )
    .await
    {
        Ok(Some(value)) => value,
        Ok(None) => {
            return json_response(&serde_json::json!({ "error": "invalid or expired challenge" }), 401);
        }
        Err(e) => {
            log::error!("Failed to consume pending registration: {:?}", e);
            return json_response(&serde_json::json!({ "error": "challenge lookup failed" }), 500);
        }
    };

    let config = match build_webauthn_config(req_url) {
        Ok(c) => c,
        Err(e) => return json_response(&serde_json::json!({ "error": e }), 400),
    };

    let registered = match webauthn::finish_registration(
        &config,
        &stored_pending.pending,
        &payload.credential,
        &app.ctx,
    ) {
        Ok(cred) => cred,
        Err(e) => {
            log::warn!("finish_registration rejected: {}", e);
            return json_response(&serde_json::json!({ "error": e.to_string() }), 401);
        }
    };

    let passkey_id = match random_uuid(&app.ctx) {
        Ok(id) => id,
        Err(e) => return json_response(&serde_json::json!({ "error": e }), 500),
    };
    let created_at_ms = now_millis(&app.ctx);
    if let Err(e) = insert_passkey(
        &app.storage,
        &passkey_id,
        &stored_pending.user_id,
        &stored_pending.passkey_name,
        &registered,
        created_at_ms,
    )
    .await
    {
        log::error!("Failed to insert passkey: {}", e);
        let status = if e.contains("UNIQUE") { 409 } else { 500 };
        return json_response(&serde_json::json!({ "error": e }), status);
    }

    let (session, cookies) = match app
        .session_mgr
        .create_session(&stored_pending.email, None, None)
        .await
    {
        Ok(result) => result,
        Err(e) => {
            log::error!("Session creation failed: {:?}", e);
            return json_response(&serde_json::json!({ "error": "session creation failed" }), 500);
        }
    };

    let set_cookies: Vec<String> = cookies.iter().map(|c| c.to_set_cookie_string()).collect();
    let credential_id_b64 = URL_SAFE_NO_PAD.encode(&registered.credential_id);
    json_response_with_cookies(
        &serde_json::json!({
            "status": "ok",
            "email": stored_pending.email,
            "credential_id": credential_id_b64,
            "session_id": session.id,
        }),
        200,
        &set_cookies,
    )
}

async fn handle_passkey_login_start(
    app: &LazyApp,
    req: &web_sys::Request,
    req_url: &Url,
) -> web_sys::Response {
    let body_text = read_body_text(req).await;
    let payload: PasskeyLoginStartRequest = match serde_json::from_str(&body_text) {
        Ok(p) => p,
        Err(e) => {
            return json_response(&serde_json::json!({ "error": format!("invalid JSON: {e}") }), 400);
        }
    };

    let email = payload.email.trim().to_string();
    if email.is_empty() {
        return json_response(&serde_json::json!({ "error": "email is required" }), 400);
    }

    let user_id = match find_user_id_by_email(&app.storage, &email).await {
        Ok(Some(id)) => id,
        Ok(None) => {
            return json_response(&serde_json::json!({ "error": "no passkeys found for email" }), 404);
        }
        Err(e) => {
            log::error!("User lookup failed: {}", e);
            return json_response(&serde_json::json!({ "error": e }), 500);
        }
    };

    let passkeys = match list_passkeys_for_user(&app.storage, &user_id).await {
        Ok(rows) => rows,
        Err(e) => {
            log::error!("Passkey list failed: {}", e);
            return json_response(&serde_json::json!({ "error": e }), 500);
        }
    };
    if passkeys.is_empty() {
        return json_response(&serde_json::json!({ "error": "no passkeys found for email" }), 404);
    }

    let config = match build_webauthn_config(req_url) {
        Ok(c) => c,
        Err(e) => return json_response(&serde_json::json!({ "error": e }), 400),
    };

    let allow_ids: Vec<Vec<u8>> = passkeys.into_iter().map(|pk| pk.credential_id).collect();
    let (options, pending) = match webauthn::start_authentication(&config, &allow_ids, &app.ctx) {
        Ok(result) => result,
        Err(e) => {
            log::error!("start_authentication failed: {}", e);
            return json_response(&serde_json::json!({ "error": e.to_string() }), 400);
        }
    };

    let challenge_id = match random_challenge_id(&app.ctx) {
        Ok(id) => id,
        Err(e) => return json_response(&serde_json::json!({ "error": e }), 500),
    };

    let kv_key = format!("{PASSKEY_AUTH_PREFIX}{challenge_id}");
    let stored = StoredPendingAuthentication {
        user_id,
        email,
        pending,
    };
    if let Err(e) = KeyValueStore::set(app.storage.as_ref(), &kv_key, stored).await {
        log::error!("Failed to store pending authentication: {:?}", e);
        return json_response(&serde_json::json!({ "error": "failed to store challenge" }), 500);
    }

    json_response(
        &serde_json::json!({
            "challenge_id": challenge_id,
            "options": options,
        }),
        200,
    )
}

async fn handle_passkey_login_finish(
    app: &LazyApp,
    req: &web_sys::Request,
    req_url: &Url,
) -> web_sys::Response {
    let body_text = read_body_text(req).await;
    let payload: PasskeyLoginFinishRequest = match serde_json::from_str(&body_text) {
        Ok(p) => p,
        Err(e) => {
            return json_response(&serde_json::json!({ "error": format!("invalid JSON: {e}") }), 400);
        }
    };

    let challenge_id = payload.challenge_id.trim();
    if challenge_id.is_empty() {
        return json_response(&serde_json::json!({ "error": "challenge_id is required" }), 400);
    }

    // Consume the challenge atomically before verification to stop replays.
    let kv_key = format!("{PASSKEY_AUTH_PREFIX}{challenge_id}");
    let stored_pending = match KeyValueStore::take::<StoredPendingAuthentication>(
        app.storage.as_ref(),
        &kv_key,
    )
    .await
    {
        Ok(Some(value)) => value,
        Ok(None) => {
            return json_response(&serde_json::json!({ "error": "invalid or expired challenge" }), 401);
        }
        Err(e) => {
            log::error!("Failed to consume pending authentication: {:?}", e);
            return json_response(&serde_json::json!({ "error": "challenge lookup failed" }), 500);
        }
    };

    let cred_id_b64 = payload
        .credential
        .raw_id
        .as_deref()
        .unwrap_or(&payload.credential.id);
    let credential_id = match URL_SAFE_NO_PAD.decode(cred_id_b64) {
        Ok(bytes) => bytes,
        Err(_) => {
            return json_response(&serde_json::json!({ "error": "invalid credential id" }), 401);
        }
    };

    let passkey = match find_passkey_for_user_by_credential_id(
        &app.storage,
        &stored_pending.user_id,
        &credential_id,
    )
    .await
    {
        Ok(Some(pk)) => pk,
        Ok(None) => {
            return json_response(&serde_json::json!({ "error": "unknown credential" }), 401);
        }
        Err(e) => {
            log::error!("Passkey lookup failed: {}", e);
            return json_response(&serde_json::json!({ "error": e }), 500);
        }
    };

    let public_key = match webauthn::parse_cose_public_key(&passkey.credential_public_key) {
        Ok(key) => key,
        Err(e) => {
            log::error!("Stored passkey key parse failed: {}", e);
            return json_response(&serde_json::json!({ "error": "stored passkey is invalid" }), 500);
        }
    };
    let stored_cred = webauthn::StoredCredential {
        credential_id: passkey.credential_id,
        public_key_cose: passkey.credential_public_key,
        algorithm: public_key.algorithm(),
        sign_count: passkey.counter,
    };

    let config = match build_webauthn_config(req_url) {
        Ok(c) => c,
        Err(e) => return json_response(&serde_json::json!({ "error": e }), 400),
    };

    let verified = match webauthn::finish_authentication(
        &config,
        &stored_pending.pending,
        &stored_cred,
        &payload.credential,
        &app.ctx,
    ) {
        Ok(result) => result,
        Err(e) => {
            log::warn!("finish_authentication rejected: {}", e);
            return json_response(&serde_json::json!({ "error": e.to_string() }), 401);
        }
    };

    let used_at_ms = now_millis(&app.ctx);
    if let Err(e) = update_passkey_usage(&app.storage, &passkey.id, verified.sign_count, used_at_ms).await {
        log::error!("Failed to update passkey counter: {}", e);
        return json_response(&serde_json::json!({ "error": e }), 500);
    }

    let (session, cookies) = match app
        .session_mgr
        .create_session(&stored_pending.email, None, None)
        .await
    {
        Ok(result) => result,
        Err(e) => {
            log::error!("Session creation failed: {:?}", e);
            return json_response(&serde_json::json!({ "error": "session creation failed" }), 500);
        }
    };

    let set_cookies: Vec<String> = cookies.iter().map(|c| c.to_set_cookie_string()).collect();
    json_response_with_cookies(
        &serde_json::json!({
            "status": "ok",
            "email": stored_pending.email,
            "session_id": session.id,
            "sign_count": verified.sign_count,
        }),
        200,
        &set_cookies,
    )
}

async fn handle_list_passkeys(app: &LazyApp, req: &web_sys::Request) -> web_sys::Response {
    let Some(session) = authenticate_session(app, req).await else {
        return json_response(&serde_json::json!({ "error": "not authenticated" }), 401);
    };

    let user_id = match find_user_id_by_email(&app.storage, &session.user_id).await {
        Ok(Some(id)) => id,
        Ok(None) => return json_response(&serde_json::json!({ "passkeys": [] }), 200),
        Err(e) => {
            log::error!("User lookup failed: {}", e);
            return json_response(&serde_json::json!({ "error": e }), 500);
        }
    };

    match list_passkeys_for_user(&app.storage, &user_id).await {
        Ok(passkeys) => {
            let items: Vec<serde_json::Value> = passkeys
                .into_iter()
                .map(|pk| {
                    serde_json::json!({
                        "id": pk.id,
                        "name": pk.name,
                        "counter": pk.counter,
                        "created_at": pk.created_at,
                        "last_used_at": pk.last_used_at,
                    })
                })
                .collect();
            json_response(&serde_json::json!({ "passkeys": items }), 200)
        }
        Err(e) => {
            log::error!("Passkey list failed: {}", e);
            json_response(&serde_json::json!({ "error": e }), 500)
        }
    }
}

// ===========================================================================
// Existing page and note route handlers (async)
// ===========================================================================

fn handle_home(_app: &LazyApp, req: &web_sys::Request) -> web_sys::Response {
    let cookie_values = get_cookie_header(req);
    let logged_in = if let Some(ref cookies) = cookie_values {
        let token = extract_session_token_from_cookie(&[cookies.clone()]);
        token.is_some()
    } else {
        false
    };

    if logged_in {
        redirect_response("/dashboard", "Redirecting to dashboard...")
    } else {
        redirect_response("/register", "Redirecting to registration...")
    }
}

fn handle_get_register() -> web_sys::Response {
    html_response(&render_register(None), 200)
}

async fn handle_post_register(app: &LazyApp, req: &web_sys::Request) -> web_sys::Response {
    let body = read_body_text(req).await;
    let (email, password) = parse_credentials_from_body(&body);

    if email.is_empty() || password.is_empty() {
        return html_response(&render_register(Some("Email and password required")), 400);
    }
    if password.len() < 6 {
        return html_response(
            &render_register(Some("Password must be at least 6 characters")),
            400,
        );
    }

    match user_exists_async(&app.storage, &email).await {
        Ok(true) => {
            return html_response(
                &render_register(Some("An account with this email already exists")),
                400,
            );
        }
        Err(e) => {
            log::error!("User check failed: {:?}", e);
            return html_response(&render_register(Some("Internal server error")), 500);
        }
        Ok(false) => {}
    }

    let argon2 = Argon2::default();
    let salt = SaltString::generate(&mut OsRng);
    let password_hash = match argon2.hash_password(password.as_bytes(), &salt) {
        Ok(h) => h.to_string(),
        Err(e) => {
            log::error!("argon2 hash failed: {:?}", e);
            return html_response(&render_register(Some("Internal server error")), 500);
        }
    };

    match create_user_async(&app.storage, &email, &password_hash).await {
        Ok(_) => redirect_response("/login", "Account created. Redirecting to login..."),
        Err(e) => {
            log::error!("Create user failed: {:?}", e);
            html_response(&render_register(Some("Failed to create account")), 500)
        }
    }
}

fn handle_get_login() -> web_sys::Response {
    html_response(&render_login(None), 200)
}

async fn handle_post_login(app: &LazyApp, req: &web_sys::Request) -> web_sys::Response {
    let body = read_body_text(req).await;
    let (email, password) = parse_credentials_from_body(&body);
    log::info!("Login attempt: email={}, body_len={}", email, body.len());

    if email.is_empty() || password.is_empty() {
        return html_response(&render_login(Some("Email and password required")), 400);
    }

    let password_hash = match find_user_password_hash(&app.storage, &email).await {
        Ok(Some(hash)) => {
            log::info!("Found hash: {}", &hash[..30.min(hash.len())]);
            hash
        }
        Ok(None) => {
            log::info!("User not found or password not set");
            return html_response(&render_login(Some("Invalid credentials")), 401);
        }
        Err(e) => {
            log::error!("User lookup failed: {:?}", e);
            return html_response(&render_login(Some("Internal server error")), 500);
        }
    };

    let parsed_hash = match PasswordHash::new(&password_hash) {
        Ok(h) => h,
        Err(e) => {
            log::info!("PasswordHash::new failed: {:?}", e);
            return html_response(&render_login(Some("Invalid credentials")), 401);
        }
    };

    if Argon2::default()
        .verify_password(password.as_bytes(), &parsed_hash)
        .is_err()
    {
        log::info!("Argon2 verify failed for password");
        return html_response(&render_login(Some("Invalid credentials")), 401);
    }
    log::info!("Argon2 verify OK");

    let (session, cookies) = match app.session_mgr.create_session(&email, None, None).await {
        Ok(result) => result,
        Err(e) => {
            log::error!("Session creation failed: {:?}", e);
            return html_response(&render_login(Some("Internal server error")), 500);
        }
    };

    let init = web_sys::ResponseInit::new();
    init.set_status(302);
    let headers = web_sys::Headers::new().unwrap();
    headers.set("Location", "/dashboard").unwrap();
    for cookie in cookies {
        headers.append("Set-Cookie", &cookie.to_set_cookie_string()).unwrap();
    }
    init.set_headers(&headers);
    web_sys::Response::new_with_opt_str_and_init(
        Some(&format!(r#"{{"status":"ok","session_id":"{}"}}"#, session.id)),
        &init,
    )
    .unwrap()
}

async fn handle_dashboard(app: &LazyApp, req: &web_sys::Request) -> web_sys::Response {
    match authenticate_session(app, req).await {
        Some(session) => html_response(&render_dashboard(&session.user_id), 200),
        None => redirect_response("/login", "Redirecting to login..."),
    }
}

async fn handle_logout(app: &LazyApp, req: &web_sys::Request) -> web_sys::Response {
    if let Some(session) = authenticate_session(app, req).await {
        let _ = app.session_mgr.revoke_session(&session.id).await;
    }

    let config = SessionConfig::default();
    let init = web_sys::ResponseInit::new();
    init.set_status(302);
    let headers = web_sys::Headers::new().unwrap();
    headers.set("Location", "/login").unwrap();
    headers
        .append(
            "Set-Cookie",
            &format!("{}=; Path=/; HttpOnly; Max-Age=0; SameSite=Lax", config.token_cookie_name),
        )
        .unwrap();
    headers
        .append("Set-Cookie", &format!("{}=; Path=/; Max-Age=0", config.data_cookie_name))
        .unwrap();
    init.set_headers(&headers);
    web_sys::Response::new_with_opt_str_and_init(Some("Logged out. Redirecting..."), &init).unwrap()
}

// ===========================================================================
// Note handlers — KV operations via D1WasmStorage async methods
// ===========================================================================

async fn handle_save_note(app: &LazyApp, req: &web_sys::Request) -> web_sys::Response {
    let Some(session) = authenticate_session(app, req).await else {
        return json_response(&serde_json::json!({"error": "not authenticated"}), 401);
    };

    let body = read_body_text(req).await;
    let note = if let Ok(json) = serde_json::from_str::<serde_json::Value>(&body) {
        json.get("note").and_then(|v| v.as_str()).unwrap_or("").to_string()
    } else {
        String::new()
    };

    if note.is_empty() {
        return json_response(&serde_json::json!({"error": "note is required"}), 400);
    }

    let key = format!("note:{}", session.user_id);
    match KeyValueStore::set(app.storage.as_ref(), &key, note.clone()).await {
        Ok(()) => {
            log::info!("Stored note for {} via D1 async", session.user_id);
            json_response(&serde_json::json!({"status": "ok", "note": note}), 200)
        }
        Err(e) => {
            log::error!("Note set failed: {:?}", e);
            json_response(&serde_json::json!({"error": format!("storage failed: {e}")}), 500)
        }
    }
}

async fn handle_get_note(app: &LazyApp, req: &web_sys::Request) -> web_sys::Response {
    let Some(session) = authenticate_session(app, req).await else {
        return json_response(&serde_json::json!({"error": "not authenticated"}), 401);
    };

    let key = format!("note:{}", session.user_id);
    match KeyValueStore::get::<String>(app.storage.as_ref(), &key).await {
        Ok(Some(note)) => {
            log::info!("Retrieved note for {} via D1 async", session.user_id);
            json_response(&serde_json::json!({"note": note}), 200)
        }
        Ok(None) => json_response(&serde_json::json!({"note": ""}), 200),
        Err(e) => {
            log::error!("Note get failed: {:?}", e);
            json_response(&serde_json::json!({"error": format!("storage failed: {e}")}), 500)
        }
    }
}
