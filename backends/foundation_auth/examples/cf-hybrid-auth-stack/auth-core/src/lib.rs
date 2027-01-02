//! Auth Core Cloudflare Worker (Worker 1 of the hybrid authentication stack).
//!
//! This Worker owns Cloudflare D1 (`DB`), Cloudflare `SEND_EMAIL`, the
//! SQLite-backed [`AuthStateDo`] Durable Object, and the re-exported
//! [`VaultRegistryDo`] and [`SecretsVaultDo`] Durable Objects from
//! `foundation_secrets::worker`.
//!
//! Runtime secrets load strictly through [`foundation_secrets::SecretBag`]
//! (Service Binding `SECRETS_VAULT` first, scoped vault token over HTTPS next,
//! deploy-time environment fallback last) and fail closed when any required
//! secret is absent.

#![cfg(target_family = "wasm")]

pub mod auth_state_do;
pub mod oidc;

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use foundation_auth::company_access::{AccountId, TenantId, TenantStatus};
use foundation_auth::server::config::TotpKeyRing;
use foundation_auth::server::handlers::{HandlerResponse, IdpError, IdpHandlerCore};
use foundation_auth::server::services::tenant_cedar::{
    is_super_admin, is_tenant_action_allowed, is_tenant_service_allowed, load_tenant_status,
};
use foundation_auth::server::services::{SessionService, SqlAuditSink};
use foundation_auth::server::storage::{self, HandlerStorage};
use foundation_auth::server::{IdpConfig, IdpServer};
use foundation_auth::shared::credential_store::KvCredentialStore;
use foundation_auth::SessionConfig;
use foundation_compact::SendWrapper;
use foundation_context::Ctx;
use foundation_core::url::Uri;
use foundation_db::core::schema::{MigrationRunner, DB_CORE};
use foundation_db::core::storage_provider::{DataValue, QueryStore as _};
use foundation_db::{D1Database, D1WasmStorage};
use foundation_email::{
    CloudflareBindingEmailSender, EmailError, EmailLimits, EmailMessage, EmailReceipt, EmailSender,
};
use foundation_http::{SimpleIncomingRequest, SimpleMethod};
use foundation_netio::netcap::ConnectionContext;
use foundation_netio::shared::http::{Proto, SendSafeBody, SimpleHeader, SimpleUrl};
use foundation_secrets::worker::{
    SecretsEdgeRouter, SecretsVaultDo as GenericSecretsVaultDo,
    VaultRegistryDo as GenericVaultRegistryDo,
};
use foundation_secrets::{SecretBag, SecretBagConfig, SecretBagSource, SecretManifest};
use futures_lite::StreamExt;
use serde::Deserialize;
use sha2::{Digest as _, Sha256};
use tracing::{error, info, instrument, warn};
use url::Url;
use wasm_bindgen::JsValue;
use worker::{
    durable_object, event, Context, DurableObject, Env, Headers, Request, Response, Result as WResult,
    State,
};

pub use auth_state_do::{AuthStateDo, DoAuthStateKvStore};
use oidc::{
    discovery_document, find_client, generate_auth_code, pkce_s256, store_auth_code,
    take_auth_code, upsert_client, HybridOAuthClient, OidcSigner, PendingAuthCode,
    CREATE_HYBRID_OAUTH_CLIENTS_SQL, TOKEN_TTL_SECONDS,
};

const SECRETS_MANIFEST_TOML: &str = include_str!("../secrets.toml");
const SECRETS_VAULT_DO_BINDING: &str = "SECRETS_VAULT_DO";
const DEFAULT_EMAIL_FROM: &str = "auth@ewetumo.com";
const DEFAULT_SECRETS_ENVIRONMENT: &str = "prod";

// ===========================================================================
// Re-exported Secrets Durable Objects from `foundation_secrets::worker`
// ===========================================================================

/// Singleton SQLite Durable Object that stores the named vault registry.
#[durable_object]
pub struct VaultRegistryDo {
    inner: GenericVaultRegistryDo,
}

impl DurableObject for VaultRegistryDo {
    fn new(state: State, env: Env) -> Self {
        console_error_panic_hook::set_once();
        Self {
            inner: GenericVaultRegistryDo::new(state, env)
                .with_secrets_vault_binding(SECRETS_VAULT_DO_BINDING),
        }
    }

    async fn fetch(&self, req: Request) -> WResult<Response> {
        self.inner.fetch(req).await
    }
}

/// Isolated per-vault SQLite Durable Object keyed by validated vault name.
#[durable_object]
pub struct SecretsVaultDo {
    inner: GenericSecretsVaultDo,
}

impl DurableObject for SecretsVaultDo {
    fn new(state: State, env: Env) -> Self {
        console_error_panic_hook::set_once();
        Self {
            inner: GenericSecretsVaultDo::new(state, env),
        }
    }

    async fn fetch(&self, req: Request) -> WResult<Response> {
        self.inner.fetch(req).await
    }
}

// ===========================================================================
// Per-request D1 email capture + optional Cloudflare SEND_EMAIL forwarding
// ===========================================================================

struct D1CapturedEmailSender {
    storage: Arc<D1WasmStorage>,
    send_email: Option<SendWrapper<JsValue>>,
    limits: EmailLimits,
}

impl D1CapturedEmailSender {
    fn new(storage: Arc<D1WasmStorage>, send_email: Option<JsValue>) -> Self {
        Self {
            storage,
            send_email: send_email.map(SendWrapper::new),
            limits: EmailLimits::default(),
        }
    }
}

#[async_trait::async_trait]
impl EmailSender for D1CapturedEmailSender {
    async fn send(&self, message: &EmailMessage, ctx: &Ctx) -> Result<EmailReceipt, EmailError> {
        message.validate(&self.limits)?;
        let env = ctx
            .require_env()
            .map_err(|err| EmailError::MissingContext(err.to_string()))?;
        let message_id = env.ids().next_id().to_string();
        let created_at = now_millis(ctx);
        let recipients: Vec<String> = message.to.iter().map(|a| a.email.clone()).collect();
        let recipient = recipients.join(", ");
        let text_body = message.text.clone().unwrap_or_default();
        let html_body = match &message.html {
            Some(html) => DataValue::Text(html.clone()),
            None => DataValue::Null,
        };

        self.storage
            .execute(
                "INSERT INTO demo_outbox (id, recipient, subject, text_body, html_body, delivery_status, delivery_error, created_at) \
                 VALUES (?, ?, ?, ?, ?, 'captured', NULL, ?)",
                &[
                    DataValue::Text(message_id.clone()),
                    DataValue::Text(recipient),
                    DataValue::Text(message.subject.clone()),
                    DataValue::Text(text_body),
                    html_body,
                    DataValue::Integer(created_at),
                ],
            )
            .await
            .map_err(|err| EmailError::Transport(format!("failed to capture email in D1: {err}")))?;

        if let Some(cf_binding) = self.send_email.as_ref().map(|b| (**b).clone()) {
            let cf_sender = CloudflareBindingEmailSender::new(cf_binding);
            let (status, error_val) = match cf_sender.send(message, ctx).await {
                Ok(_) => ("sent", DataValue::Null),
                Err(err) => {
                    warn!(error = %err, "Cloudflare SEND_EMAIL forward failed");
                    ("failed", DataValue::Text(err.to_string()))
                }
            };
            let _ = self
                .storage
                .execute(
                    "UPDATE demo_outbox SET delivery_status = ?, delivery_error = ? WHERE id = ?",
                    &[
                        DataValue::Text(status.to_string()),
                        error_val,
                        DataValue::Text(message_id.clone()),
                    ],
                )
                .await;
        }

        Ok(EmailReceipt {
            message_id,
            provider: "d1_outbox".to_string(),
            accepted_at_ms: created_at,
        })
    }
}

// ===========================================================================
// Per-request Auth Core State (fresh D1 binding + refreshable SecretBag)
// ===========================================================================

struct AuthCoreApp {
    core: IdpHandlerCore<DoAuthStateKvStore>,
    storage: Arc<D1WasmStorage>,
    kv: DoAuthStateKvStore,
    session_service: SessionService<KvCredentialStore<DoAuthStateKvStore>>,
    signer: OidcSigner,
    ctx: Ctx,
    issuer_url: String,
    secrets_source: SecretBagSource,
}

thread_local! {
    static CACHED_SECRETS: RefCell<Option<SecretBag>> = const { RefCell::new(None) };
}

static MIGRATIONS_READY: AtomicBool = AtomicBool::new(false);

struct ResolvedSecrets {
    setup_secret: String,
    owner_email: String,
    session_secret: String,
    totp_secret: String,
    source: SecretBagSource,
}

async fn load_or_refresh_secrets(env: &Env, ctx: &Ctx) -> Result<ResolvedSecrets, String> {
    let manifest = SecretManifest::parse_toml(SECRETS_MANIFEST_TOML)
        .map_err(|err| format!("secrets.toml parse failed: {err}"))?;
    let secrets_env = env_string(env, "SECRETS_ENVIRONMENT")
        .unwrap_or_else(|| DEFAULT_SECRETS_ENVIRONMENT.to_string());

    let cached = CACHED_SECRETS.with(|slot| slot.borrow_mut().take());
    let mut secret_bag = match cached {
        Some(mut bag) => {
            if let Err(err) = bag
                .refresh_if_stale_worker(&manifest, &secrets_env, env, ctx)
                .await
            {
                CACHED_SECRETS.with(|slot| {
                    *slot.borrow_mut() = Some(bag);
                });
                return Err(format!("secret refresh failed (fail-closed): {err}"));
            }
            bag
        }
        None => SecretBag::load_worker(
            &manifest,
            &secrets_env,
            env,
            SecretBagConfig::default(),
            ctx,
        )
        .await
        .map_err(|err| format!("required secrets unavailable (fail-closed): {err}"))?,
    };

    let setup_secret = secret_bag
        .require("PLATFORM_SETUP_SECRET")
        .map_err(|err| err.to_string())?
        .to_string();
    let owner_email = secret_bag
        .require("PLATFORM_OWNER_EMAIL")
        .map_err(|err| err.to_string())?
        .to_string();
    let session_secret = secret_bag
        .require("SESSION_SIGNING_SECRET")
        .map_err(|err| err.to_string())?
        .to_string();
    let totp_secret = secret_bag
        .require("TOTP_ENCRYPTION_KEY")
        .map_err(|err| err.to_string())?
        .to_string();
    let source = secret_bag.source();

    // Keep the refreshed SecretBag in thread-local cache for subsequent requests.
    let _ = &mut secret_bag;
    CACHED_SECRETS.with(|slot| {
        *slot.borrow_mut() = Some(secret_bag);
    });

    Ok(ResolvedSecrets {
        setup_secret,
        owner_email,
        session_secret,
        totp_secret,
        source,
    })
}

fn now_millis(ctx: &Ctx) -> i64 {
    foundation_compact::time::unix_millis(ctx.clock().wall_now())
}

fn now_seconds(ctx: &Ctx) -> i64 {
    foundation_compact::time::unix_seconds(ctx.clock().wall_now())
}

fn env_string(env: &Env, name: &str) -> Option<String> {
    env.secret(name)
        .ok()
        .map(|v| v.to_string())
        .or_else(|| env.var(name).ok().map(|v| v.to_string()))
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
}

fn derive_key_32(raw: &str) -> [u8; 32] {
    let digest = Sha256::digest(raw.as_bytes());
    let mut key = [0u8; 32];
    key.copy_from_slice(&digest[..32]);
    key
}

fn derive_vault_key_32(env: &Env, totp_secret: &str) -> [u8; 32] {
    if let Some(raw) = env_string(env, "VAULT_ENCRYPTION_KEY") {
        return derive_key_32(&raw);
    }
    let mut hasher = Sha256::new();
    hasher.update(b"foundation_auth:vault:v1:");
    hasher.update(totp_secret.as_bytes());
    let digest = hasher.finalize();
    let mut key = [0u8; 32];
    key.copy_from_slice(&digest[..32]);
    key
}

fn allowed_embed_origins(env: &Env) -> Vec<String> {
    let Some(raw) = env_string(env, "ALLOWED_EMBED_ORIGINS") else {
        return Vec::new();
    };
    raw.split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned)
        .collect()
}

fn matching_cors_origin(req: &Request, env: &Env) -> Option<String> {
    let origin = req.headers().get("Origin").ok().flatten()?;
    let trimmed = origin.trim();
    if trimmed.is_empty() || trimmed == "null" {
        return None;
    }
    let allowed = allowed_embed_origins(env);
    allowed
        .into_iter()
        .find(|candidate| candidate.eq_ignore_ascii_case(trimmed))
}

fn apply_cors_headers(mut resp: Response, allowed_origin: Option<&str>) -> WResult<Response> {
    let Some(origin) = allowed_origin else {
        return Ok(resp);
    };
    let headers = resp.headers_mut();
    headers.set("Access-Control-Allow-Origin", origin)?;
    headers.set("Access-Control-Allow-Credentials", "true")?;
    headers.set(
        "Access-Control-Allow-Methods",
        "GET, POST, PUT, DELETE, OPTIONS",
    )?;
    headers.set(
        "Access-Control-Allow-Headers",
        "Content-Type, Authorization, X-Tenant-Id",
    )?;
    headers.set("Vary", "Origin")?;
    Ok(resp)
}

fn is_dispatched_api_route(path: &str) -> bool {
    if path.starts_with("/auth/v1/")
        || path == "/api/auth/sign-in-methods"
        || path.starts_with("/api/auth/admin/security/")
        || path == "/api/auth/admin/vaults"
        || path == "/api/auth/admin/vault"
        || path.starts_with("/api/auth/admin/vault/")
    {
        return true;
    }
    if let Some(rest) = path.strip_prefix("/api/auth/tenants/") {
        let mut parts = rest.split('/');
        let tenant_id = parts.next().unwrap_or("");
        let section = parts.next().unwrap_or("");
        if !tenant_id.is_empty() {
            return matches!(section, "sign-in-methods" | "vault" | "providers");
        }
    }
    false
}

fn normalize_issuer_origin(req_url: &Url) -> String {
    let scheme = req_url.scheme();
    let port_suffix = req_url.port().map(|p| format!(":{p}")).unwrap_or_default();
    match req_url.host_str() {
        Some("127.0.0.1" | "::1" | "[::1]") | None => format!("{scheme}://localhost{port_suffix}"),
        Some(host) => format!("{scheme}://{host}{port_suffix}"),
    }
}

fn json_response(body: &serde_json::Value, status: u16) -> WResult<Response> {
    let headers = Headers::new();
    headers.set("Content-Type", "application/json")?;
    let serialized = serde_json::to_string(body).unwrap_or_else(|_| "{}".to_string());
    Ok(Response::ok(serialized)?
        .with_status(status)
        .with_headers(headers))
}

fn redirect_response(location: &str) -> WResult<Response> {
    let headers = Headers::new();
    headers.set("Location", location)?;
    Ok(Response::empty()?.with_status(302).with_headers(headers))
}

#[instrument(skip_all)]
async fn build_request_app(env: &Env, req_url: &Url) -> Result<AuthCoreApp, String> {
    let ctx = Ctx::try_host().map_err(|err| format!("host context init failed: {err}"))?;

    // Fail closed when any required secret is missing. Refresh when stale.
    let secrets = load_or_refresh_secrets(env, &ctx).await?;

    // Bind D1 fresh on every request to avoid cross-request I/O errors in Workers.
    let d1_db = env
        .d1("DB")
        .map_err(|err| format!("D1 binding error: {err:?}"))?;
    let db = Arc::new(D1Database::from(d1_db));
    let storage = Arc::new(D1WasmStorage::new(Arc::clone(&db), "auth_core"));

    if !MIGRATIONS_READY.load(Ordering::Acquire) {
        let runner = MigrationRunner::from_static(&DB_CORE);
        runner
            .run_async(&foundation_db::EmptyFs::new(), storage.as_ref())
            .await
            .map_err(|err| format!("DB_CORE migration failed: {err:?}"))?;

        storage
            .execute(
                "CREATE TABLE IF NOT EXISTS demo_outbox ( \
                    id TEXT PRIMARY KEY, \
                    recipient TEXT NOT NULL, \
                    subject TEXT NOT NULL, \
                    text_body TEXT NOT NULL, \
                    html_body TEXT, \
                    delivery_status TEXT NOT NULL DEFAULT 'captured', \
                    delivery_error TEXT, \
                    created_at INTEGER NOT NULL \
                )",
                &[],
            )
            .await
            .map_err(|err| format!("demo_outbox schema init failed: {err:?}"))?;

        storage
            .execute(CREATE_HYBRID_OAUTH_CLIENTS_SQL, &[])
            .await
            .map_err(|err| format!("hybrid_oauth_clients schema init failed: {err:?}"))?;

        MIGRATIONS_READY.store(true, Ordering::Release);
    }

    // Derive issuer_url per request when ISSUER_URL is unset so Host headers never poison global state.
    let issuer_url =
        env_string(env, "ISSUER_URL").unwrap_or_else(|| normalize_issuer_origin(req_url));
    let email_from =
        env_string(env, "EMAIL_FROM").unwrap_or_else(|| DEFAULT_EMAIL_FROM.to_string());
    let session_key = derive_key_32(&secrets.session_secret);
    let totp_key = derive_key_32(&secrets.totp_secret);
    let vault_key = derive_vault_key_32(env, &secrets.totp_secret);
    let secure_cookies = issuer_url.starts_with("https://");

    let mut allowed_origins = vec![issuer_url.clone()];
    let request_origin = req_url.origin().ascii_serialization();
    if request_origin != issuer_url && request_origin != "null" {
        allowed_origins.push(request_origin);
    }
    if let Some(extra) = env_string(env, "ALLOWED_ORIGINS") {
        for origin in extra.split(',').map(str::trim).filter(|s| !s.is_empty()) {
            allowed_origins.push(origin.to_string());
        }
    }
    for origin in allowed_embed_origins(env) {
        if !allowed_origins.iter().any(|existing| existing == &origin) {
            allowed_origins.push(origin);
        }
    }

    let config = IdpConfig::new(issuer_url.clone(), &ctx)
        .map_err(|err| format!("IdpConfig init failed: {err}"))?
        .with_session_key(session_key.to_vec())
        .with_totp_keys(TotpKeyRing::new("k1", totp_key))
        .with_vault_keys(TotpKeyRing::new("v1", vault_key))
        .with_secure_cookies(secure_cookies)
        .with_email_from(email_from)
        .with_strict_csrf_headers(true)
        .with_allowed_origins(allowed_origins)
        .with_platform_setup_secret(secrets.setup_secret)
        .with_platform_owner_email(secrets.owner_email);

    let auth_state_ns = env
        .durable_object(auth_state_do::AUTH_STATE_BINDING)
        .map_err(|err| format!("AUTH_STATE Durable Object binding missing: {err}"))?;
    let auth_state_stub = auth_state_ns
        .id_from_name(auth_state_do::AUTH_STATE_INSTANCE)
        .map_err(|err| format!("AUTH_STATE id_from_name failed: {err}"))?
        .get_stub()
        .map_err(|err| format!("AUTH_STATE get_stub failed: {err}"))?;
    let kv = DoAuthStateKvStore::new(auth_state_stub);

    let env_js: &JsValue = env.as_ref();
    let send_email_binding = js_sys::Reflect::get(env_js, &JsValue::from_str("SEND_EMAIL"))
        .ok()
        .filter(|v| !v.is_null() && !v.is_undefined() && v.is_object());

    let query_store: Arc<dyn foundation_db::QueryStore> = storage.clone();
    let handler_storage = Arc::new(HandlerStorage::new(
        Arc::clone(&query_store),
        kv.clone(),
        ctx.clone(),
    ));
    let audit_sink = Arc::new(SqlAuditSink::new(Arc::clone(&query_store), ctx.clone()));
    let email_sender: Arc<dyn EmailSender> = Arc::new(D1CapturedEmailSender::new(
        Arc::clone(&storage),
        send_email_binding,
    ));

    let server = IdpServer::try_new(config, Arc::clone(&handler_storage), ctx.clone())
        .map_err(|err| format!("IdpServer init failed: {err}"))?
        .with_route_prefix("/oauth")
        .with_audit_sink(audit_sink)
        .with_email_sender(email_sender);

    let core = server.into_handler_core();
    let session_service = SessionService::over_store(
        KvCredentialStore::new(kv.clone()),
        SessionConfig {
            secure_cookies,
            ..SessionConfig::default()
        },
        &session_key,
        ctx.clone(),
    )
    .map_err(|err| format!("SessionService init failed: {err}"))?;
    let signer = OidcSigner::from_secret(&secrets.session_secret);

    Ok(AuthCoreApp {
        core,
        storage,
        kv,
        session_service,
        signer,
        ctx,
        issuer_url,
        secrets_source: secrets.source,
    })
}

async fn platform_has_owner(storage: &D1WasmStorage) -> Result<bool, String> {
    let mut stream = storage
        .query("SELECT COUNT(*) AS cnt FROM super_admin", &[])
        .await
        .map_err(|err| format!("super_admin query failed: {err}"))?;
    match stream.next().await {
        Some(Ok(row)) => {
            let count: i64 = row
                .get_by_name("cnt")
                .map_err(|err| format!("super_admin count read failed: {err}"))?;
            Ok(count > 0)
        }
        Some(Err(err)) => Err(format!("super_admin read failed: {err}")),
        None => Ok(false),
    }
}

fn extract_cookie(req: &Request, name: &str) -> Option<String> {
    let cookie_header = req.headers().get("Cookie").ok().flatten()?;
    for part in cookie_header.split(';') {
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

async fn current_session_user(app: &AuthCoreApp, req: &Request) -> Option<(String, String, bool)> {
    let cookie_name = app.session_service.token_cookie_name();
    let token = extract_cookie(req, cookie_name)?;
    let session = app.session_service.get_session(&token).await.ok().flatten()?;
    let user = storage::find_user_by_id(app.storage.as_ref(), &session.user_id)
        .await
        .ok()
        .flatten()?;
    if user.is_deleted() || user.is_disabled() {
        return None;
    }
    let super_admin = is_super_admin(app.storage.as_ref(), &user.id)
        .await
        .unwrap_or(false);
    Some((user.id, user.email, super_admin))
}

async fn resolve_tenant_account_id(
    storage: &D1WasmStorage,
    tenant_id: &str,
    main_user_id: &str,
) -> Result<String, String> {
    let mut stream = storage
        .query(
            "SELECT local_account_id FROM tenant_user_links WHERE main_user_id = ? AND tenant_id = ?",
            &[
                DataValue::Text(main_user_id.to_string()),
                DataValue::Text(tenant_id.to_string()),
            ],
        )
        .await
        .map_err(|err| format!("tenant_user_links query failed: {err}"))?;
    match stream.next().await {
        Some(Ok(row)) => row
            .get_by_name::<String>("local_account_id")
            .map_err(|err| format!("tenant_user_links read failed: {err}")),
        Some(Err(err)) => Err(format!("tenant_user_links row error: {err}")),
        None => Ok(main_user_id.to_string()),
    }
}

async fn user_tenant_roles(
    storage: &D1WasmStorage,
    tenant_id: &str,
    user_id: &str,
) -> Result<Vec<String>, String> {
    let account_id = resolve_tenant_account_id(storage, tenant_id, user_id).await?;
    let mut stream = storage
        .query(
            "SELECT role FROM tenant_memberships WHERE tenant_id = ? AND account_id = ? AND state = 'active'",
            &[
                DataValue::Text(tenant_id.to_string()),
                DataValue::Text(account_id),
            ],
        )
        .await
        .map_err(|err| format!("tenant_memberships role query failed: {err}"))?;
    let mut roles = Vec::new();
    while let Some(item) = stream.next().await {
        let row = item.map_err(|err| format!("tenant_memberships role row error: {err}"))?;
        let role = row
            .get_by_name::<String>("role")
            .map_err(|err| format!("tenant_memberships role read failed: {err}"))?;
        roles.push(role);
    }
    Ok(roles)
}

async fn user_is_tenant_member(
    storage: &D1WasmStorage,
    tenant_id: &str,
    user_id: &str,
) -> Result<bool, String> {
    let account_id = resolve_tenant_account_id(storage, tenant_id, user_id).await?;
    let mut stream = storage
        .query(
            "SELECT 1 FROM tenant_memberships WHERE tenant_id = ? AND account_id = ? AND state = 'active' LIMIT 1",
            &[
                DataValue::Text(tenant_id.to_string()),
                DataValue::Text(account_id),
            ],
        )
        .await
        .map_err(|err| format!("tenant_memberships membership query failed: {err}"))?;
    match stream.next().await {
        Some(Ok(_)) => Ok(true),
        Some(Err(err)) => Err(format!("tenant_memberships membership row error: {err}")),
        None => Ok(false),
    }
}

async fn to_simple_request(
    req: &mut Request,
    req_url: &Url,
    max_body_bytes: usize,
) -> Result<SimpleIncomingRequest, IdpError> {
    let method = match req.method().to_string().as_str() {
        "GET" => SimpleMethod::GET,
        "POST" => SimpleMethod::POST,
        "PUT" => SimpleMethod::PUT,
        "DELETE" => SimpleMethod::DELETE,
        "PATCH" => SimpleMethod::PATCH,
        "HEAD" => SimpleMethod::HEAD,
        "OPTIONS" => SimpleMethod::OPTIONS,
        other => {
            return Err(IdpError::BadRequest(format!(
                "Unsupported HTTP method: {other}"
            )));
        }
    };

    let body_bytes = if matches!(method, SimpleMethod::GET | SimpleMethod::HEAD) {
        Vec::new()
    } else {
        let bytes = req
            .bytes()
            .await
            .map_err(|err| IdpError::BadRequest(format!("Failed to read request body: {err}")))?;
        if bytes.len() > max_body_bytes {
            return Err(IdpError::PayloadTooLarge(max_body_bytes));
        }
        bytes
    };

    let mut headers = std::collections::BTreeMap::new();
    for (k, v) in req.headers() {
        headers
            .entry(SimpleHeader::from(k))
            .or_insert_with(Vec::new)
            .push(v);
    }

    let path_and_query = match req_url.query() {
        Some(q) if !q.is_empty() => format!("{}?{q}", req_url.path()),
        _ => req_url.path().to_string(),
    };
    let request_uri = Uri::parse(&path_and_query)
        .map_err(|err| IdpError::BadRequest(format!("Invalid URI: {err}")))?;

    Ok(SimpleIncomingRequest {
        proto: Proto::HTTP11,
        request_uri,
        request_url: SimpleUrl::url_with_query(&path_and_query),
        body: if body_bytes.is_empty() {
            None
        } else {
            Some(SendSafeBody::Bytes(body_bytes))
        },
        body_readiness: None,
        headers,
        method,
        extensions: None,
        connection: Arc::new(ConnectionContext::default()),
    })
}

fn handler_response_to_worker(resp: HandlerResponse) -> WResult<Response> {
    let headers = Headers::new();
    for (k, v) in &resp.headers {
        headers.append(k, v)?;
    }
    if matches!(resp.status, 301 | 302 | 303 | 307 | 308) {
        return Ok(Response::empty()?.with_status(resp.status).with_headers(headers));
    }
    if !resp
        .headers
        .iter()
        .any(|(k, _)| k.eq_ignore_ascii_case("content-type"))
    {
        headers.set("Content-Type", "application/json")?;
    }
    let body = serde_json::to_string(&resp.body).unwrap_or_else(|_| "{}".to_string());
    Ok(Response::ok(body)?
        .with_status(resp.status)
        .with_headers(headers))
}

fn idp_error_to_worker(err: IdpError) -> WResult<Response> {
    let (status, code) = match &err {
        IdpError::BadRequest(_) => (400, "invalid_request"),
        IdpError::Unauthorized(_) => (401, "invalid_token"),
        IdpError::Forbidden(_) => (403, "access_denied"),
        IdpError::NotFound(_) => (404, "not_found"),
        IdpError::Conflict(_) => (409, "conflict"),
        IdpError::PayloadTooLarge(_) => (413, "payload_too_large"),
        IdpError::Locked(_) => (423, "account_locked"),
        IdpError::TooManyRequests(_) => (429, "too_many_requests"),
        IdpError::AuditUnavailable(_) | IdpError::ServiceUnavailable(_) => {
            (503, "service_unavailable")
        }
        IdpError::Internal(_) => (500, "server_error"),
    };
    json_response(
        &serde_json::json!({
            "error": code,
            "error_description": err.to_string(),
        }),
        status,
    )
}

#[derive(Deserialize)]
struct RegisterClientRequest {
    client_id: String,
    name: String,
    tenant_id: String,
    redirect_uris: Vec<String>,
    #[serde(default = "default_scopes")]
    allowed_scopes: String,
}

fn default_scopes() -> String {
    "openid profile email".to_string()
}

async fn handle_register_client(app: &AuthCoreApp, req: &mut Request) -> WResult<Response> {
    let Some((caller_id, _, super_admin)) = current_session_user(app, req).await else {
        return json_response(
            &serde_json::json!({ "error": "unauthorized", "error_description": "Session authentication required." }),
            401,
        );
    };
    let payload: RegisterClientRequest = match req.json().await {
        Ok(p) => p,
        Err(err) => {
            return json_response(
                &serde_json::json!({ "error": "invalid_request", "error_description": format!("Invalid JSON: {err}") }),
                400,
            );
        }
    };
    if payload.client_id.trim().is_empty()
        || payload.tenant_id.trim().is_empty()
        || payload.redirect_uris.is_empty()
    {
        return json_response(
            &serde_json::json!({ "error": "invalid_request", "error_description": "client_id, tenant_id, and redirect_uris are required." }),
            400,
        );
    }

    let client_id = payload.client_id.trim().to_string();
    let tenant_id = payload.tenant_id.trim().to_string();

    let caller_account_id =
        match resolve_tenant_account_id(app.storage.as_ref(), &tenant_id, &caller_id).await {
            Ok(id) => id,
            Err(err) => {
                return json_response(
                    &serde_json::json!({ "error": "server_error", "error_description": err }),
                    500,
                );
            }
        };
    let tenant_admin = match is_tenant_action_allowed(
        app.storage.as_ref(),
        &TenantId::new(&tenant_id),
        &AccountId::new(&caller_account_id),
        "tenant_admin",
    )
    .await
    {
        Ok(allowed) => allowed,
        Err(err) => {
            return json_response(
                &serde_json::json!({ "error": "server_error", "error_description": err }),
                500,
            );
        }
    };
    if !super_admin && !tenant_admin {
        return json_response(
            &serde_json::json!({ "error": "access_denied", "error_description": "SuperAdmin or tenant administrator required." }),
            403,
        );
    }

    match find_client(app.storage.as_ref(), &client_id).await {
        Ok(Some(existing)) if existing.tenant_id != tenant_id && !super_admin => {
            return json_response(
                &serde_json::json!({
                    "error": "forbidden",
                    "error_description": "Client identifier already belongs to another tenant.",
                }),
                403,
            );
        }
        Ok(_) => {}
        Err(err) => {
            return json_response(
                &serde_json::json!({ "error": "server_error", "error_description": err }),
                500,
            );
        }
    }

    let client = HybridOAuthClient {
        client_id,
        name: payload.name.trim().to_string(),
        tenant_id,
        redirect_uris: payload.redirect_uris,
        allowed_scopes: payload.allowed_scopes,
    };
    if let Err(err) = upsert_client(app.storage.as_ref(), &client, now_millis(&app.ctx)).await {
        return json_response(&serde_json::json!({ "error": err }), 500);
    }
    json_response(&serde_json::json!({ "client": client }), 201)
}

async fn handle_oauth_authorize(
    app: &AuthCoreApp,
    req: &Request,
    req_url: &Url,
) -> WResult<Response> {
    let params: HashMap<String, String> = req_url
        .query_pairs()
        .map(|(k, v)| (k.into_owned(), v.into_owned()))
        .collect();

    let Some(client_id) = params.get("client_id").filter(|s| !s.is_empty()) else {
        return json_response(
            &serde_json::json!({ "error": "invalid_request", "error_description": "Missing client_id" }),
            400,
        );
    };
    let Some(redirect_uri) = params.get("redirect_uri").filter(|s| !s.is_empty()) else {
        return json_response(
            &serde_json::json!({ "error": "invalid_request", "error_description": "Missing redirect_uri" }),
            400,
        );
    };
    if params.get("response_type").map(String::as_str) != Some("code") {
        return json_response(
            &serde_json::json!({ "error": "unsupported_response_type", "error_description": "response_type must be code" }),
            400,
        );
    }
    let Some(code_challenge) = params.get("code_challenge").filter(|s| !s.is_empty()) else {
        return json_response(
            &serde_json::json!({ "error": "invalid_request", "error_description": "PKCE code_challenge is required" }),
            400,
        );
    };
    let method = params
        .get("code_challenge_method")
        .map(String::as_str)
        .unwrap_or("S256");
    if method != "S256" {
        return json_response(
            &serde_json::json!({ "error": "invalid_request", "error_description": "Only PKCE S256 is supported" }),
            400,
        );
    }

    let client = match find_client(app.storage.as_ref(), client_id).await {
        Ok(Some(c)) => c,
        Ok(None) => {
            return json_response(
                &serde_json::json!({ "error": "invalid_client", "error_description": "Unknown client_id" }),
                400,
            );
        }
        Err(err) => return json_response(&serde_json::json!({ "error": err }), 500),
    };
    if !client.redirect_uris.iter().any(|u| u == redirect_uri) {
        return json_response(
            &serde_json::json!({ "error": "invalid_request", "error_description": "redirect_uri is not registered for client" }),
            400,
        );
    }

    if let Some(requested_tenant) = params.get("tenant_id").filter(|s| !s.is_empty()) {
        if requested_tenant != &client.tenant_id {
            return json_response(
                &serde_json::json!({
                    "error": "access_denied",
                    "error_description": "Requested tenant_id does not match client tenant binding",
                }),
                403,
            );
        }
    }

    // Validate requested OAuth scopes against client.allowed_scopes and require openid.
    let allowed_scopes: HashSet<&str> = client.allowed_scopes.split_whitespace().collect();
    let requested_scopes: Vec<&str> = match params
        .get("scope")
        .map(String::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        Some(raw) => raw.split_whitespace().collect(),
        None => client.allowed_scopes.split_whitespace().collect(),
    };
    if !requested_scopes.contains(&"openid") {
        return json_response(
            &serde_json::json!({
                "error": "invalid_scope",
                "error_description": "OIDC authorization requests must include the openid scope",
            }),
            400,
        );
    }
    for s in &requested_scopes {
        if !allowed_scopes.contains(s) {
            return json_response(
                &serde_json::json!({
                    "error": "invalid_scope",
                    "error_description": format!("Scope '{s}' is not allowed for client '{}'", client.client_id),
                }),
                400,
            );
        }
    }
    let scope = requested_scopes.join(" ");

    // Verify tenant is active before issuing any authorization code.
    let tenant_id = TenantId::new(&client.tenant_id);
    match load_tenant_status(app.storage.as_ref(), &tenant_id).await {
        Ok(Some(TenantStatus::Active)) => {}
        Ok(Some(TenantStatus::Suspended)) => {
            return json_response(
                &serde_json::json!({
                    "error": "access_denied",
                    "error_description": "Tenant is suspended",
                }),
                403,
            );
        }
        Ok(None) => {
            return json_response(
                &serde_json::json!({
                    "error": "access_denied",
                    "error_description": "Tenant not found",
                }),
                403,
            );
        }
        Err(err) => {
            return json_response(
                &serde_json::json!({
                    "error": "server_error",
                    "error_description": err,
                }),
                500,
            );
        }
    }

    let Some((user_id, email, super_admin)) = current_session_user(app, req).await else {
        return json_response(
            &serde_json::json!({
                "status": "login_required",
                "login_url": "/login",
                "client_id": client.client_id,
                "tenant_id": client.tenant_id,
            }),
            401,
        );
    };

    let account_id =
        match resolve_tenant_account_id(app.storage.as_ref(), &client.tenant_id, &user_id).await {
            Ok(id) => id,
            Err(err) => {
                return json_response(
                    &serde_json::json!({ "error": "server_error", "error_description": err }),
                    500,
                );
            }
        };
    let mut roles = match user_tenant_roles(app.storage.as_ref(), &client.tenant_id, &user_id).await
    {
        Ok(r) => r,
        Err(err) => {
            return json_response(
                &serde_json::json!({ "error": "server_error", "error_description": err }),
                500,
            );
        }
    };
    let is_member =
        match user_is_tenant_member(app.storage.as_ref(), &client.tenant_id, &user_id).await {
            Ok(m) => m,
            Err(err) => {
                return json_response(
                    &serde_json::json!({ "error": "server_error", "error_description": err }),
                    500,
                );
            }
        };
    let service_allowed = match is_tenant_service_allowed(
        app.storage.as_ref(),
        &tenant_id,
        &AccountId::new(&account_id),
        &client.tenant_id,
    )
    .await
    {
        Ok(allowed) => allowed,
        Err(err) => {
            return json_response(
                &serde_json::json!({ "error": "server_error", "error_description": err }),
                500,
            );
        }
    };
    if !super_admin && (!is_member || !service_allowed) {
        return json_response(
            &serde_json::json!({
                "error": "access_denied",
                "error_description": "User is not an authorized active member of the client tenant",
            }),
            403,
        );
    }
    if super_admin && !roles.iter().any(|r| r == "tenant_owner" || r == "administrator") {
        roles.push("platform_super_admin".to_string());
    }

    let code = match generate_auth_code(&app.ctx) {
        Ok(c) => c,
        Err(err) => return json_response(&serde_json::json!({ "error": err }), 500),
    };
    let nonce = params.get("nonce").cloned().filter(|s| !s.is_empty());
    let expires_at_secs = now_seconds(&app.ctx) + (oidc::AUTH_CODE_TTL_MS / 1000);

    let pending = PendingAuthCode {
        client_id: client.client_id,
        user_id,
        email,
        tenant_id: client.tenant_id,
        roles,
        redirect_uri: redirect_uri.clone(),
        code_challenge: code_challenge.clone(),
        scope,
        nonce,
        expires_at_secs,
    };

    if let Err(err) = store_auth_code(&app.kv, &code, &pending).await {
        return json_response(&serde_json::json!({ "error": err }), 500);
    }

    let sep = if redirect_uri.contains('?') { '&' } else { '?' };
    let mut target = format!("{redirect_uri}{sep}code={}", urlencoding::encode(&code));
    if let Some(state) = params.get("state").filter(|s| !s.is_empty()) {
        target.push_str("&state=");
        target.push_str(&urlencoding::encode(state));
    }
    redirect_response(&target)
}

async fn handle_oauth_token(app: &AuthCoreApp, req: &mut Request) -> WResult<Response> {
    let body_text = req.text().await.unwrap_or_default();
    let content_type = req
        .headers()
        .get("Content-Type")
        .ok()
        .flatten()
        .unwrap_or_default();

    let params: HashMap<String, String> = if content_type.contains("application/json") {
        serde_json::from_str::<HashMap<String, String>>(&body_text).unwrap_or_default()
    } else {
        url::form_urlencoded::parse(body_text.as_bytes())
            .map(|(k, v)| (k.into_owned(), v.into_owned()))
            .collect()
    };

    if params.get("grant_type").map(String::as_str) != Some("authorization_code") {
        return json_response(
            &serde_json::json!({ "error": "unsupported_grant_type", "error_description": "Only authorization_code grant is supported" }),
            400,
        );
    }
    let Some(code) = params.get("code").filter(|s| !s.is_empty()) else {
        return json_response(
            &serde_json::json!({ "error": "invalid_request", "error_description": "Missing code" }),
            400,
        );
    };
    let Some(client_id) = params.get("client_id").filter(|s| !s.is_empty()) else {
        return json_response(
            &serde_json::json!({ "error": "invalid_request", "error_description": "Missing client_id" }),
            400,
        );
    };
    let Some(redirect_uri) = params.get("redirect_uri").filter(|s| !s.is_empty()) else {
        return json_response(
            &serde_json::json!({ "error": "invalid_request", "error_description": "Missing redirect_uri" }),
            400,
        );
    };
    let Some(code_verifier) = params.get("code_verifier").filter(|s| !s.is_empty()) else {
        return json_response(
            &serde_json::json!({ "error": "invalid_request", "error_description": "Missing PKCE code_verifier" }),
            400,
        );
    };

    // Atomic single-use take from AuthStateDo rejects replay and concurrent use.
    let pending = match take_auth_code(&app.kv, code).await {
        Ok(Some(p)) => p,
        Ok(None) => {
            return json_response(
                &serde_json::json!({
                    "error": "invalid_grant",
                    "error_description": "Authorization code is invalid, expired, or already used",
                }),
                400,
            );
        }
        Err(err) => return json_response(&serde_json::json!({ "error": err }), 500),
    };

    let now = now_seconds(&app.ctx);
    if pending.expires_at_secs <= now {
        return json_response(
            &serde_json::json!({ "error": "invalid_grant", "error_description": "Authorization code expired" }),
            400,
        );
    }
    if pending.client_id != *client_id || pending.redirect_uri != *redirect_uri {
        return json_response(
            &serde_json::json!({ "error": "invalid_grant", "error_description": "client_id or redirect_uri mismatch" }),
            400,
        );
    }

    let computed_challenge = pkce_s256(code_verifier);
    if computed_challenge != pending.code_challenge {
        return json_response(
            &serde_json::json!({ "error": "invalid_grant", "error_description": "PKCE code_verifier mismatch" }),
            400,
        );
    }

    let exp = now + TOKEN_TTL_SECONDS;
    let jti = app
        .ctx
        .require_env()
        .map(|env| env.ids().next_id().to_string())
        .unwrap_or_else(|_| "jti-fallback".to_string());

    let access_claims = serde_json::json!({
        "iss": app.issuer_url,
        "sub": pending.user_id,
        "aud": pending.client_id,
        "exp": exp,
        "iat": now,
        "jti": jti,
        "scope": pending.scope,
        "client_id": pending.client_id,
        "email": pending.email,
        "tenant_id": pending.tenant_id,
        "roles": pending.roles,
        "token_use": "tenant_access",
    });

    let mut id_claims = serde_json::json!({
        "iss": app.issuer_url,
        "sub": pending.user_id,
        "aud": pending.client_id,
        "exp": exp,
        "iat": now,
        "email": pending.email,
        "tenant_id": pending.tenant_id,
        "roles": pending.roles,
    });
    if let Some(ref nonce) = pending.nonce {
        id_claims["nonce"] = serde_json::Value::String(nonce.clone());
    }

    let access_token = match app.signer.sign_jwt(&access_claims) {
        Ok(tok) => tok,
        Err(err) => return json_response(&serde_json::json!({ "error": err }), 500),
    };
    let id_token = match app.signer.sign_jwt(&id_claims) {
        Ok(tok) => tok,
        Err(err) => return json_response(&serde_json::json!({ "error": err }), 500),
    };

    info!(
        client_id = %pending.client_id,
        tenant_id = %pending.tenant_id,
        "issued OIDC token pair via AuthStateDo atomic take"
    );

    json_response(
        &serde_json::json!({
            "access_token": access_token,
            "id_token": id_token,
            "token_type": "Bearer",
            "expires_in": TOKEN_TTL_SECONDS,
            "scope": pending.scope,
            "tenant_id": pending.tenant_id,
        }),
        200,
    )
}

async fn handle_outbox(app: &AuthCoreApp) -> WResult<Response> {
    let Ok(mut stream) = app
        .storage
        .query(
            "SELECT id, recipient, subject, text_body, delivery_status, created_at \
             FROM demo_outbox ORDER BY created_at DESC LIMIT 20",
            &[],
        )
        .await
    else {
        return json_response(&serde_json::json!({ "messages": [] }), 200);
    };
    let mut messages = Vec::new();
    while let Some(item) = stream.next().await {
        if let Ok(row) = item {
            messages.push(serde_json::json!({
                "id": row.get_by_name::<String>("id").unwrap_or_default(),
                "recipient": row.get_by_name::<String>("recipient").unwrap_or_default(),
                "subject": row.get_by_name::<String>("subject").unwrap_or_default(),
                "text_body": row.get_by_name::<String>("text_body").unwrap_or_default(),
                "delivery_status": row.get_by_name::<String>("delivery_status").unwrap_or_default(),
                "created_at": row.get_by_name::<i64>("created_at").unwrap_or(0),
            }));
        }
    }
    json_response(&serde_json::json!({ "messages": messages }), 200)
}

/// Auth Core Cloudflare Worker HTTP entry point.
#[event(fetch)]
#[instrument(skip_all)]
async fn fetch(mut req: Request, env: Env, _ctx: Context) -> WResult<Response> {
    console_error_panic_hook::set_once();

    let req_url = req.url()?;
    let path = req_url.path().to_string();
    let method = req.method().to_string();
    let cors_origin = matching_cors_origin(&req, &env);

    // Handle CORS preflight requests for configured embed origins.
    if method == "OPTIONS" && cors_origin.is_some() {
        let resp = Response::empty()?.with_status(204);
        return apply_cors_headers(resp, cors_origin.as_deref());
    }

    // Route internal vault management and secret resolution to SecretsEdgeRouter.
    if path.starts_with("/internal/vaults") || path == "/healthz" {
        return SecretsEdgeRouter::new()
            .with_secrets_vault_binding(SECRETS_VAULT_DO_BINDING)
            .fetch(&env, req)
            .await;
    }

    let app = match build_request_app(&env, &req_url).await {
        Ok(a) => a,
        Err(err) => {
            error!(error = %err, "Auth Core initialization failed");
            let resp = json_response(
                &serde_json::json!({ "error": "service_unavailable", "error_description": err }),
                503,
            )?;
            return apply_cors_headers(resp, cors_origin.as_deref());
        }
    };

    if method == "GET" && path == "/health" {
        let owner_bootstrapped = platform_has_owner(app.storage.as_ref())
            .await
            .unwrap_or(false);
        return json_response(
            &serde_json::json!({
                "status": "ok",
                "service": "auth-core",
                "auth_state_do": true,
                "secrets_source": format!("{:?}", app.secrets_source),
                "owner_bootstrapped": owner_bootstrapped,
                "issuer_url": app.issuer_url,
            }),
            200,
        );
    }

    if method == "GET" && path == "/setup" {
        let owner_bootstrapped = match platform_has_owner(app.storage.as_ref()).await {
            Ok(flag) => flag,
            Err(err) => {
                return json_response(
                    &serde_json::json!({ "error": "service_unavailable", "error_description": err }),
                    503,
                );
            }
        };
        return json_response(
            &serde_json::json!({
                "owner_bootstrapped": owner_bootstrapped,
                "setup_required": !owner_bootstrapped,
            }),
            200,
        );
    }

    if method == "GET" && path == "/.well-known/openid-configuration" {
        return json_response(&discovery_document(&app.issuer_url), 200);
    }

    if method == "GET" && path == "/.well-known/jwks.json" {
        return json_response(&app.signer.jwks_json(), 200);
    }

    if method == "GET" && path == "/oauth/authorize" {
        return handle_oauth_authorize(&app, &req, &req_url).await;
    }

    if method == "POST" && path == "/oauth/token" {
        return handle_oauth_token(&app, &mut req).await;
    }

    if method == "POST" && path == "/oauth/clients" {
        return handle_register_client(&app, &mut req).await;
    }

    if method == "GET" && path == "/api/auth/me" {
        let Some((user_id, email, super_admin)) = current_session_user(&app, &req).await else {
            return json_response(
                &serde_json::json!({ "authenticated": false }),
                401,
            );
        };
        return json_response(
            &serde_json::json!({
                "authenticated": true,
                "user_id": user_id,
                "email": email,
                "is_super_admin": super_admin,
            }),
            200,
        );
    }

    if method == "GET" && path == "/api/auth/outbox" {
        let Some((_user_id, _email, super_admin)) = current_session_user(&app, &req).await else {
            return json_response(
                &serde_json::json!({
                    "error": "unauthorized",
                    "error_description": "Central session cookie required for outbox inspection",
                }),
                401,
            );
        };
        if !super_admin {
            return json_response(
                &serde_json::json!({
                    "error": "access_denied",
                    "error_description": "Platform SuperAdmin role required",
                }),
                403,
            );
        }
        return handle_outbox(&app).await;
    }

    // Central admin endpoint: requires central session cookie with SuperAdmin,
    // never accepts tenant OIDC bearer tokens.
    if method == "GET" && path == "/api/auth/admin/summary" {
        let Some((user_id, email, super_admin)) = current_session_user(&app, &req).await else {
            return json_response(
                &serde_json::json!({
                    "error": "unauthorized",
                    "error_description": "Central session cookie required for admin endpoints",
                }),
                401,
            );
        };
        if !super_admin {
            return json_response(
                &serde_json::json!({
                    "error": "access_denied",
                    "error_description": "Platform SuperAdmin role required",
                }),
                403,
            );
        }
        return json_response(
            &serde_json::json!({
                "scope": "central_admin",
                "user_id": user_id,
                "email": email,
            }),
            200,
        );
    }

    if is_dispatched_api_route(&path) {
        let max_bytes = app.core.config().max_request_body_bytes;
        let simple_req = match to_simple_request(&mut req, &req_url, max_bytes).await {
            Ok(r) => r,
            Err(err) => {
                let resp = idp_error_to_worker(err)?;
                return apply_cors_headers(resp, cors_origin.as_deref());
            }
        };
        let resp = match app.core.dispatch(&app.ctx, &simple_req).await {
            Ok(resp) => handler_response_to_worker(resp)?,
            Err(err) => idp_error_to_worker(err)?,
        };
        return apply_cors_headers(resp, cors_origin.as_deref());
    }

    let resp = json_response(
        &serde_json::json!({
            "error": "not_found",
            "error_description": format!("Unknown endpoint: {path}"),
        }),
        404,
    )?;
    apply_cors_headers(resp, cors_origin.as_deref())
}
