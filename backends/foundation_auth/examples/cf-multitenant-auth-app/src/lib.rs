#![allow(clippy::pedantic)]
#![allow(clippy::missing_errors_doc)]
#![allow(clippy::missing_panics_doc)]

//! Cloudflare Workers multi-tenant authentication showcase application.
//!
//! This Worker mounts `foundation_auth::server::handlers::IdpHandlerCore`
//! directly on Cloudflare D1, Cedar policy evaluation, and `foundation_email`.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::sync::{Arc, OnceLock};

use foundation_auth::company_access::{AccountId, TenantId};
use foundation_auth::server::config::TotpKeyRing;
use foundation_auth::server::handlers::{HandlerResponse, IdpError, IdpHandlerCore};
use foundation_auth::server::models::User;
use foundation_auth::server::services::tenant_cedar::{
    grant_report_permission, is_super_admin, is_tenant_action_allowed,
};
use foundation_auth::server::services::{
    hash_password, validate_password, verify_password, AuditOutcome, AuditRecord, AuditSink,
    ProviderCrypto, ProviderService, SessionService, SqlAuditSink, WebAuthnRegisterFinishRequest,
    WebAuthnService,
};
use foundation_auth::server::storage::{self, HandlerStorage};
use foundation_auth::server::{IdpConfig, IdpServer};
use foundation_auth::shared::credential_store::KvCredentialStore;
use foundation_auth::{ProviderUpdate, SessionConfig, UpstreamProvider};
use foundation_context::Ctx;
use foundation_core::url::Uri;
use foundation_db::core::errors::{StorageError, StorageResult};
use foundation_db::core::schema::{MigrationRunner, DB_CORE, MIGRATIONS};
use foundation_db::core::storage_provider::{
    AsyncListStream, DataValue, KeyValueStore, QueryStore,
};
use foundation_db::{D1Database, D1WasmStorage};
use foundation_email::{
    CloudflareBindingEmailSender, EmailAddress, EmailError, EmailLimits, EmailMessage,
    EmailReceipt, EmailSender,
};
use foundation_http::{SimpleIncomingRequest, SimpleMethod};
use foundation_netio::netcap::ConnectionContext;
use foundation_netio::shared::http::{Proto, SendSafeBody, SimpleHeader, SimpleUrl};
use futures_lite::StreamExt;
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use sha2::{Digest, Sha256};
use url::Url;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;

const SETUP_HTML: &str = include_str!("../templates/setup.html");
const LOGIN_HTML: &str = include_str!("../templates/login.html");
const REGISTER_HTML: &str = include_str!("../templates/register.html");
const DASHBOARD_HTML: &str = include_str!("../templates/dashboard.html");
const DEFAULT_EMAIL_FROM: &str = "auth@ewetumo.com";
const DEFAULT_SESSION_SECRET: &str = "cf-multitenant-demo-session-signing-key-2026";
const DEFAULT_TOTP_SECRET: &str = "cf-multitenant-demo-totp-encryption-key-2026";
const DEFAULT_SECRETS_ENVIRONMENT: &str = "prod";
const DEFAULT_SETUP_SECRET_KEY: &str = "bootstrap/PLATFORM_SETUP_SECRET";
const DEFAULT_OWNER_EMAIL_KEY: &str = "bootstrap/PLATFORM_OWNER_EMAIL";
const MISSING_SETUP_SECRET_MSG: &str = "PLATFORM_SETUP_SECRET is not configured. Inject it via foundation-secrets or wrangler secret put.";
const MISSING_OWNER_EMAIL_MSG: &str = "PLATFORM_OWNER_EMAIL is not configured. Inject it via foundation-secrets or wrangler secret put.";
const SETUP_EMAIL_SENT_KEY: &str = "platform:setup_email_sent";

// ===========================================================================
// D1-backed KeyValueStore over DB_CORE's `kv_store` table
// ===========================================================================

/// D1-backed key-value store that persists sessions, WebAuthn challenges,
/// MFA challenges, and password reset codes in the `kv_store` table.
#[derive(Clone)]
struct D1KvStore {
    storage: Arc<D1WasmStorage>,
}

impl D1KvStore {
    fn new(storage: Arc<D1WasmStorage>) -> Self {
        Self { storage }
    }
}

#[async_trait::async_trait]
impl KeyValueStore for D1KvStore {
    async fn get<V: DeserializeOwned + Send + 'static>(
        &self,
        key: &str,
    ) -> StorageResult<Option<V>> {
        let mut stream = self
            .storage
            .query(
                "SELECT value FROM kv_store WHERE key = ?",
                &[DataValue::Text(key.to_string())],
            )
            .await?;
        match stream.next().await {
            Some(Ok(row)) => {
                let raw: String = row.get_by_name("value")?;
                let parsed: V = serde_json::from_str(&raw)
                    .map_err(|e| StorageError::Serialization(e.to_string()))?;
                Ok(Some(parsed))
            }
            Some(Err(e)) => Err(e),
            None => Ok(None),
        }
    }

    async fn set<V: Serialize + Send + 'static>(&self, key: &str, value: V) -> StorageResult<()> {
        let encoded = serde_json::to_string(&value)
            .map_err(|e| StorageError::Serialization(e.to_string()))?;
        self.storage
            .execute(
                "INSERT INTO kv_store (key, value, updated_at) \
                 VALUES (?, ?, strftime('%s', 'now') * 1000) \
                 ON CONFLICT(key) DO UPDATE SET value = excluded.value, updated_at = excluded.updated_at",
                &[DataValue::Text(key.to_string()), DataValue::Text(encoded)],
            )
            .await?;
        Ok(())
    }

    async fn delete(&self, key: &str) -> StorageResult<()> {
        self.storage
            .execute(
                "DELETE FROM kv_store WHERE key = ?",
                &[DataValue::Text(key.to_string())],
            )
            .await?;
        Ok(())
    }

    fn take_is_atomic(&self) -> bool {
        true
    }

    async fn take<V: DeserializeOwned + Send + 'static>(
        &self,
        key: &str,
    ) -> StorageResult<Option<V>> {
        let mut stream = self
            .storage
            .query(
                "DELETE FROM kv_store WHERE key = ? RETURNING value",
                &[DataValue::Text(key.to_string())],
            )
            .await?;
        match stream.next().await {
            Some(Ok(row)) => {
                let raw: String = row.get_by_name("value")?;
                let parsed: V = serde_json::from_str(&raw)
                    .map_err(|e| StorageError::Serialization(e.to_string()))?;
                Ok(Some(parsed))
            }
            Some(Err(e)) => Err(e),
            None => Ok(None),
        }
    }

    async fn exists(&self, key: &str) -> StorageResult<bool> {
        let mut stream = self
            .storage
            .query(
                "SELECT 1 FROM kv_store WHERE key = ? LIMIT 1",
                &[DataValue::Text(key.to_string())],
            )
            .await?;
        match stream.next().await {
            Some(Ok(_)) => Ok(true),
            Some(Err(e)) => Err(e),
            None => Ok(false),
        }
    }

    async fn list_keys(&self, prefix: Option<&str>) -> StorageResult<AsyncListStream> {
        let (sql, params) = match prefix {
            Some(p) => (
                "SELECT key FROM kv_store WHERE key LIKE ? ORDER BY key",
                vec![DataValue::Text(format!("{p}%"))],
            ),
            None => ("SELECT key FROM kv_store ORDER BY key", vec![]),
        };
        let mut stream = self.storage.query(sql, &params).await?;
        let mut keys = Vec::new();
        while let Some(row) = stream.next().await {
            let row = row?;
            let key: String = row.get_by_name("key")?;
            keys.push(key);
        }
        Ok(AsyncListStream::new(futures_lite::stream::iter(
            keys.into_iter().map(Ok),
        )))
    }

    async fn insert_if_absent_async<V: Serialize + Send + 'static>(
        &self,
        key: &str,
        value: V,
    ) -> StorageResult<bool> {
        let encoded = serde_json::to_string(&value)
            .map_err(|e| StorageError::Serialization(e.to_string()))?;
        let changed = self
            .storage
            .execute(
                "INSERT INTO kv_store (key, value, updated_at) \
                 VALUES (?, ?, strftime('%s', 'now') * 1000) \
                 ON CONFLICT(key) DO NOTHING",
                &[DataValue::Text(key.to_string()), DataValue::Text(encoded)],
            )
            .await?;
        Ok(changed > 0)
    }
}

// ===========================================================================
// Per-request Cloudflare SEND_EMAIL binding scope (single-threaded Wasm)
// ===========================================================================

thread_local! {
    static CURRENT_SEND_EMAIL: RefCell<Option<JsValue>> = const { RefCell::new(None) };
}

/// Clears or restores the thread-local `SEND_EMAIL` binding when a request ends.
struct SendEmailBindingGuard {
    previous: Option<JsValue>,
}

impl SendEmailBindingGuard {
    fn enter(binding: Option<JsValue>) -> Self {
        let previous = CURRENT_SEND_EMAIL.with(|slot| slot.replace(binding));
        Self { previous }
    }
}

impl Drop for SendEmailBindingGuard {
    fn drop(&mut self) {
        let previous = self.previous.take();
        CURRENT_SEND_EMAIL.with(|slot| {
            *slot.borrow_mut() = previous;
        });
    }
}

fn extract_send_email_binding(env: &worker::Env) -> Option<JsValue> {
    let env_js: &JsValue = env.as_ref();
    let binding = js_sys::Reflect::get(env_js, &JsValue::from_str("SEND_EMAIL")).ok()?;
    if binding.is_null() || binding.is_undefined() || !binding.is_object() {
        return None;
    }
    Some(binding)
}

fn current_send_email_binding() -> Option<JsValue> {
    CURRENT_SEND_EMAIL.with(|slot| slot.borrow().clone())
}

// ===========================================================================
// D1-backed Captured Email Sender (with per-request Cloudflare SEND_EMAIL)
// ===========================================================================

/// Captures every transactional email into `demo_outbox` in D1.
///
/// When the active request has a Cloudflare `SEND_EMAIL` binding, this sender
/// forwards the email through a fresh `CloudflareBindingEmailSender`.
struct D1CapturedEmailSender {
    storage: Arc<D1WasmStorage>,
    limits: EmailLimits,
}

impl D1CapturedEmailSender {
    fn new(storage: Arc<D1WasmStorage>) -> Self {
        Self {
            storage,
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
            .map_err(|e| EmailError::MissingContext(e.to_string()))?;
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
            .map_err(|e| EmailError::Transport(format!("failed to capture email in D1: {e}")))?;

        let cf_sender = current_send_email_binding().map(CloudflareBindingEmailSender::new);
        if let Some(cf_sender) = cf_sender {
            let (delivery_status, delivery_error) = match cf_sender.send(message, ctx).await {
                Ok(_) => ("sent", DataValue::Null),
                Err(err) => {
                    let err_msg = err.to_string();
                    log::warn!(
                        "Cloudflare SEND_EMAIL forward failed (outbox still captured): {err_msg}"
                    );
                    ("failed", DataValue::Text(err_msg))
                }
            };
            if let Err(err) = self
                .storage
                .execute(
                    "UPDATE demo_outbox SET delivery_status = ?, delivery_error = ? WHERE id = ?",
                    &[
                        DataValue::Text(delivery_status.to_string()),
                        delivery_error,
                        DataValue::Text(message_id.clone()),
                    ],
                )
                .await
            {
                log::warn!(
                    "Failed to record delivery status in demo_outbox for {message_id}: {err}"
                );
            }
        }

        Ok(EmailReceipt {
            message_id,
            provider: "d1_demo_outbox".to_string(),
            accepted_at_ms: created_at,
        })
    }
}

// ===========================================================================
// Lazy Worker Application State
// ===========================================================================

struct LazyApp {
    core: IdpHandlerCore<D1KvStore>,
    storage: Arc<D1WasmStorage>,
    kv_store: D1KvStore,
    email_sender: Arc<dyn EmailSender>,
    audit_sink: Arc<dyn AuditSink>,
    session_service: SessionService<KvCredentialStore<D1KvStore>>,
    webauthn_service: WebAuthnService<HandlerStorage<D1KvStore>, D1KvStore>,
    ctx: Ctx,
    issuer_url: String,
    email_from: String,
    setup_secret: Option<String>,
    owner_email: Option<String>,
    setup_secret_configured: bool,
    owner_email_configured: bool,
    migrations_applied: usize,
}

static LAZY_APP: OnceLock<Arc<LazyApp>> = OnceLock::new();

fn derive_key_32(raw: &str) -> [u8; 32] {
    let digest = Sha256::digest(raw.as_bytes());
    let mut key = [0u8; 32];
    key.copy_from_slice(&digest[..32]);
    key
}

fn env_string(env: &worker::Env, name: &str) -> Option<String> {
    env.secret(name)
        .ok()
        .map(|v| v.to_string())
        .or_else(|| env.var(name).ok().map(|v| v.to_string()))
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
}

#[derive(Default)]
struct BootstrapVaultSecrets {
    setup_secret: Option<String>,
    owner_email: Option<String>,
    google_client_id: Option<String>,
    google_client_secret: Option<String>,
    facebook_client_id: Option<String>,
    facebook_client_secret: Option<String>,
    x_client_id: Option<String>,
    x_client_secret: Option<String>,
}

fn parse_vault_secret_key(raw: &str) -> Option<(&str, &str)> {
    let (scope, name) = raw.split_once('/')?;
    let (scope, name) = (scope.trim(), name.trim());
    if scope.is_empty() || name.is_empty() || name.contains('/') {
        return None;
    }
    Some((scope, name))
}

async fn pull_bootstrap_secrets_from_vault(env: &worker::Env) -> BootstrapVaultSecrets {
    let Ok(fetcher) = env.service("SECRETS_VAULT") else {
        return BootstrapVaultSecrets::default();
    };
    let Some(vault_name) = env_string(env, "SECRETS_VAULT_NAME") else {
        return BootstrapVaultSecrets::default();
    };
    let Some(vault_token) = env_string(env, "SECRETS_VAULT_TOKEN") else {
        return BootstrapVaultSecrets::default();
    };
    let vault_env = env_string(env, "SECRETS_ENVIRONMENT")
        .or_else(|| env_string(env, "SECRETS_VAULT_ENV"))
        .unwrap_or_else(|| DEFAULT_SECRETS_ENVIRONMENT.to_string());
    let setup_key_raw = env_string(env, "SECRETS_SETUP_SECRET_KEY")
        .unwrap_or_else(|| DEFAULT_SETUP_SECRET_KEY.to_string());
    let owner_key_raw = env_string(env, "SECRETS_OWNER_EMAIL_KEY")
        .unwrap_or_else(|| DEFAULT_OWNER_EMAIL_KEY.to_string());

    let Some((setup_scope, setup_name)) = parse_vault_secret_key(&setup_key_raw) else {
        log::warn!("SECRETS_SETUP_SECRET_KEY must use '<scope>/<name>' format");
        return BootstrapVaultSecrets::default();
    };
    let Some((owner_scope, owner_name)) = parse_vault_secret_key(&owner_key_raw) else {
        log::warn!("SECRETS_OWNER_EMAIL_KEY must use '<scope>/<name>' format");
        return BootstrapVaultSecrets::default();
    };

    let mut manifest_toml = format!(
        "[{vault_env}]\nvault = \"{vault_name}\"\nPLATFORM_SETUP_SECRET = \"{setup_scope}/{setup_name}\"\nPLATFORM_OWNER_EMAIL = \"{owner_scope}/{owner_name}\"\n"
    );
    for (env_name, key_var) in [
        ("GOOGLE_CLIENT_ID", "SECRETS_GOOGLE_CLIENT_ID_KEY"),
        ("GOOGLE_CLIENT_SECRET", "SECRETS_GOOGLE_CLIENT_SECRET_KEY"),
        ("FACEBOOK_CLIENT_ID", "SECRETS_FACEBOOK_CLIENT_ID_KEY"),
        (
            "FACEBOOK_CLIENT_SECRET",
            "SECRETS_FACEBOOK_CLIENT_SECRET_KEY",
        ),
        ("X_CLIENT_ID", "SECRETS_X_CLIENT_ID_KEY"),
        ("X_CLIENT_SECRET", "SECRETS_X_CLIENT_SECRET_KEY"),
    ] {
        if let Some(raw_key) = env_string(env, key_var) {
            if let Some((scope, name)) = parse_vault_secret_key(&raw_key) {
                manifest_toml.push_str(&format!("{env_name} = \"{scope}/{name}\"\n"));
            }
        }
    }
    let payload = serde_json::json!({
        "manifest_toml": manifest_toml,
        "env": vault_env,
    })
    .to_string();

    let headers = worker::Headers::new();
    let _ = headers.set("Content-Type", "application/json");
    let _ = headers.set("Authorization", &format!("Bearer {vault_token}"));

    let mut init = worker::RequestInit::new();
    init.with_method(worker::Method::Post);
    init.with_headers(headers);
    init.with_body(Some(JsValue::from_str(&payload)));

    let url = format!("https://internal/internal/vaults/{vault_name}/secrets/pull");
    let request = match worker::Request::new_with_init(&url, &init) {
        Ok(req) => req,
        Err(err) => {
            log::warn!("Failed to build SECRETS_VAULT pull request: {err:?}");
            return BootstrapVaultSecrets::default();
        }
    };

    let http_response = match fetcher.fetch_request(request).await {
        Ok(resp) => resp,
        Err(err) => {
            log::warn!("SECRETS_VAULT pull request failed: {err:?}");
            return BootstrapVaultSecrets::default();
        }
    };
    let mut response: worker::Response = match http_response.try_into() {
        Ok(resp) => resp,
        Err(err) => {
            log::warn!("SECRETS_VAULT response conversion failed: {err:?}");
            return BootstrapVaultSecrets::default();
        }
    };

    if response.status_code() != 200 {
        log::warn!(
            "SECRETS_VAULT pull returned non-200 status {}",
            response.status_code()
        );
        return BootstrapVaultSecrets::default();
    }

    let body_text = match response.text().await {
        Ok(text) => text,
        Err(err) => {
            log::warn!("Failed to read SECRETS_VAULT response body: {err:?}");
            return BootstrapVaultSecrets::default();
        }
    };

    let parsed: serde_json::Value = match serde_json::from_str(&body_text) {
        Ok(val) => val,
        Err(err) => {
            log::warn!("Failed to parse SECRETS_VAULT response JSON: {err}");
            return BootstrapVaultSecrets::default();
        }
    };

    let env_map = parsed.get("env");
    let read_vault_str = |key: &str| -> Option<String> {
        env_map
            .and_then(|map| map.get(key))
            .and_then(serde_json::Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(ToOwned::to_owned)
    };

    BootstrapVaultSecrets {
        setup_secret: read_vault_str("PLATFORM_SETUP_SECRET"),
        owner_email: read_vault_str("PLATFORM_OWNER_EMAIL"),
        google_client_id: read_vault_str("GOOGLE_CLIENT_ID"),
        google_client_secret: read_vault_str("GOOGLE_CLIENT_SECRET"),
        facebook_client_id: read_vault_str("FACEBOOK_CLIENT_ID"),
        facebook_client_secret: read_vault_str("FACEBOOK_CLIENT_SECRET"),
        x_client_id: read_vault_str("X_CLIENT_ID"),
        x_client_secret: read_vault_str("X_CLIENT_SECRET"),
    }
}

async fn upsert_social_provider(
    service: &ProviderService<dyn QueryStore>,
    provider: UpstreamProvider,
    client_secret: &str,
) -> Result<(), String> {
    let id = provider.id.clone();
    match service.find_by_id(&id).await {
        Ok(Some(_)) => {
            let update = ProviderUpdate {
                name: Some(provider.name),
                provider_type: Some(provider.provider_type),
                client_id: Some(provider.client_id),
                authorization_url: Some(provider.authorization_url),
                token_url: Some(provider.token_url),
                userinfo_url: Some(provider.userinfo_url),
                discovery_url: Some(provider.discovery_url),
                scopes: Some(provider.scopes),
                is_active: Some(true),
                mapping_config: Some(provider.mapping_config),
            };
            service
                .update(&id, update)
                .await
                .map_err(|e| format!("failed to update social provider {id}: {e}"))?;
        }
        Ok(None) => {
            service
                .create(provider)
                .await
                .map_err(|e| format!("failed to create social provider {id}: {e}"))?;
        }
        Err(e) => {
            return Err(format!("failed to lookup social provider {id}: {e}"));
        }
    }
    service
        .set_secret(&id, client_secret)
        .await
        .map_err(|e| format!("failed to store secret for social provider {id}: {e}"))?;
    Ok(())
}

async fn sync_configured_social_providers(
    env: &worker::Env,
    vault: &BootstrapVaultSecrets,
    service: &ProviderService<dyn QueryStore>,
) -> Result<(), String> {
    let google_id = vault
        .google_client_id
        .clone()
        .or_else(|| env_string(env, "GOOGLE_CLIENT_ID"));
    let google_secret = vault
        .google_client_secret
        .clone()
        .or_else(|| env_string(env, "GOOGLE_CLIENT_SECRET"));
    if let (Some(client_id), Some(client_secret)) = (google_id, google_secret) {
        let provider = match env_string(env, "GOOGLE_ISSUER_BASE_URL") {
            Some(issuer) => UpstreamProvider::google_with_issuer(client_id, issuer),
            None => UpstreamProvider::google(client_id),
        };
        upsert_social_provider(service, provider, &client_secret).await?;
    }

    let fb_id = vault
        .facebook_client_id
        .clone()
        .or_else(|| env_string(env, "FACEBOOK_CLIENT_ID"));
    let fb_secret = vault
        .facebook_client_secret
        .clone()
        .or_else(|| env_string(env, "FACEBOOK_CLIENT_SECRET"));
    if let (Some(client_id), Some(client_secret)) = (fb_id, fb_secret) {
        let provider = match env_string(env, "FACEBOOK_API_BASE_URL") {
            Some(base) => UpstreamProvider::facebook_with_base_url(client_id, base),
            None => UpstreamProvider::facebook(client_id),
        };
        upsert_social_provider(service, provider, &client_secret).await?;
    }

    let x_id = vault
        .x_client_id
        .clone()
        .or_else(|| env_string(env, "X_CLIENT_ID"));
    let x_secret = vault
        .x_client_secret
        .clone()
        .or_else(|| env_string(env, "X_CLIENT_SECRET"));
    if let (Some(client_id), Some(client_secret)) = (x_id, x_secret) {
        let provider = match env_string(env, "X_API_BASE_URL") {
            Some(base) => UpstreamProvider::x_with_base_url(client_id, base),
            None => UpstreamProvider::x(client_id),
        };
        upsert_social_provider(service, provider, &client_secret).await?;
    }

    Ok(())
}

fn normalize_issuer_origin(req_url: &Url) -> String {
    let scheme = req_url.scheme();
    let port_suffix = req_url.port().map(|p| format!(":{p}")).unwrap_or_default();
    match req_url.host_str() {
        Some("127.0.0.1" | "::1" | "[::1]") | None => format!("{scheme}://localhost{port_suffix}"),
        Some(host) => format!("{scheme}://{host}{port_suffix}"),
    }
}

async fn ensure_demo_outbox_column(
    storage: &D1WasmStorage,
    column_def: &str,
) -> Result<(), String> {
    let sql = format!("ALTER TABLE demo_outbox ADD COLUMN {column_def}");
    match storage.execute(&sql, &[]).await {
        Ok(_) => Ok(()),
        Err(e) => {
            let msg = e.to_string().to_ascii_lowercase();
            if msg.contains("duplicate column") {
                Ok(())
            } else {
                Err(format!(
                    "demo_outbox column migration failed ({column_def}): {e}"
                ))
            }
        }
    }
}

async fn get_or_init_app(env: &worker::Env, req_url: &Url) -> Result<Arc<LazyApp>, String> {
    if let Some(app) = LAZY_APP.get() {
        return Ok(Arc::clone(app));
    }

    let d1_db = env
        .d1("DB")
        .map_err(|e| format!("D1 binding error: {e:?}"))?;
    let db = Arc::new(D1Database::from(d1_db));
    let storage = Arc::new(D1WasmStorage::new(Arc::clone(&db), "app"));

    // Run all core foundation_db migrations on D1.
    let runner = MigrationRunner::from_static(&DB_CORE);
    runner
        .run_async(&foundation_db::EmptyFs::new(), storage.as_ref())
        .await
        .map_err(|e| format!("DB_CORE migration failed: {e:?}"))?;

    // Create the demo outbox table for captured transactional emails.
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
        .map_err(|e| format!("demo_outbox schema init failed: {e:?}"))?;

    ensure_demo_outbox_column(
        storage.as_ref(),
        "delivery_status TEXT NOT NULL DEFAULT 'captured'",
    )
    .await?;
    ensure_demo_outbox_column(storage.as_ref(), "delivery_error TEXT").await?;

    let migrations_applied = count_applied_migrations(storage.as_ref())
        .await
        .unwrap_or(MIGRATIONS.len());

    let ctx = Ctx::try_host().map_err(|e| format!("host context failed: {e:?}"))?;

    let request_origin = req_url.origin().ascii_serialization();
    let issuer_url =
        env_string(env, "ISSUER_URL").unwrap_or_else(|| normalize_issuer_origin(req_url));
    let vault_secrets = pull_bootstrap_secrets_from_vault(env).await;
    let setup_secret = vault_secrets
        .setup_secret
        .clone()
        .or_else(|| env_string(env, "PLATFORM_SETUP_SECRET"));
    let owner_email = vault_secrets
        .owner_email
        .clone()
        .or_else(|| env_string(env, "PLATFORM_OWNER_EMAIL"))
        .map(|v| v.trim().to_ascii_lowercase())
        .filter(|v| !v.is_empty());
    let setup_secret_configured = setup_secret.is_some();
    let owner_email_configured = owner_email.is_some();
    let email_from =
        env_string(env, "EMAIL_FROM").unwrap_or_else(|| DEFAULT_EMAIL_FROM.to_string());
    let session_secret = env_string(env, "SESSION_SIGNING_SECRET")
        .or_else(|| env_string(env, "SESSION_SECRET"))
        .unwrap_or_else(|| DEFAULT_SESSION_SECRET.to_string());
    let totp_secret =
        env_string(env, "TOTP_ENCRYPTION_KEY").unwrap_or_else(|| DEFAULT_TOTP_SECRET.to_string());

    let session_key = derive_key_32(&session_secret);
    let totp_key = derive_key_32(&totp_secret);
    let secure_cookies = issuer_url.starts_with("https://");

    let mut allowed_origins = vec![issuer_url.clone()];
    if request_origin != issuer_url && request_origin != "null" {
        allowed_origins.push(request_origin);
    }

    let mut config = IdpConfig::new(issuer_url.clone(), &ctx)
        .map_err(|e| format!("IdpConfig init failed: {e}"))?
        .with_session_key(session_key.to_vec())
        .with_totp_keys(TotpKeyRing::new("k1", totp_key))
        .with_secure_cookies(secure_cookies)
        .with_email_from(email_from.clone())
        .with_strict_csrf_headers(false)
        .with_allowed_origins(allowed_origins.clone());

    if let Some(ref secret) = setup_secret {
        config = config.with_platform_setup_secret(secret.clone());
    }
    if let Some(ref configured_owner_email) = owner_email {
        config = config.with_platform_owner_email(configured_owner_email.clone());
    }

    let webauthn_idp_config = IdpConfig::new(issuer_url.clone(), &ctx)
        .map_err(|e| format!("WebAuthn IdpConfig init failed: {e}"))?
        .with_allowed_origins(allowed_origins);

    let kv_store = D1KvStore::new(Arc::clone(&storage));
    let query_store: Arc<dyn QueryStore> = storage.clone();
    let handler_storage = Arc::new(HandlerStorage::new(
        Arc::clone(&query_store),
        kv_store.clone(),
        ctx.clone(),
    ));
    let audit_sink: Arc<dyn AuditSink> =
        Arc::new(SqlAuditSink::new(Arc::clone(&query_store), ctx.clone()));
    let email_sender: Arc<dyn EmailSender> =
        Arc::new(D1CapturedEmailSender::new(Arc::clone(&storage)));
    let webauthn_service = WebAuthnService::new(
        Arc::new(webauthn_idp_config),
        Arc::clone(&handler_storage),
        kv_store.clone(),
        ctx.clone(),
    );

    let provider_secret_raw =
        env_string(env, "PROVIDER_SECRET_KEY").unwrap_or_else(|| session_secret.clone());
    let provider_crypto =
        ProviderCrypto::from_key_bytes(derive_key_32(&provider_secret_raw), "default");
    let provider_service: Arc<ProviderService<dyn QueryStore>> = Arc::new(ProviderService::new(
        Arc::clone(&query_store),
        provider_crypto,
        ctx.clone(),
    ));
    sync_configured_social_providers(env, &vault_secrets, provider_service.as_ref()).await?;

    let server = IdpServer::try_new(config, Arc::clone(&handler_storage), ctx.clone())
        .map_err(|e| format!("IdpServer init failed: {e}"))?
        .with_route_prefix("/oidc")
        .with_social_login_enabled(true)
        .with_provider_service(provider_service)
        .with_audit_sink(Arc::clone(&audit_sink))
        .with_email_sender(Arc::clone(&email_sender));

    let core = server.into_handler_core();
    let session_service = SessionService::over_store(
        KvCredentialStore::new(kv_store.clone()),
        SessionConfig {
            secure_cookies,
            ..Default::default()
        },
        &session_key,
        ctx.clone(),
    )
    .map_err(|e| format!("SessionService init failed: {e}"))?;

    let app = Arc::new(LazyApp {
        core,
        storage,
        kv_store,
        email_sender,
        audit_sink,
        session_service,
        webauthn_service,
        ctx,
        issuer_url,
        email_from,
        setup_secret,
        owner_email,
        setup_secret_configured,
        owner_email_configured,
        migrations_applied,
    });

    if LAZY_APP.set(Arc::clone(&app)).is_err() {
        if let Some(existing) = LAZY_APP.get() {
            return Ok(Arc::clone(existing));
        }
    }
    Ok(app)
}

async fn count_applied_migrations(storage: &D1WasmStorage) -> Result<usize, String> {
    let mut stream = storage
        .query("SELECT COUNT(*) AS cnt FROM _migrations", &[])
        .await
        .map_err(|e| e.to_string())?;
    match stream.next().await {
        Some(Ok(row)) => {
            let count: i64 = row.get_by_name("cnt").map_err(|e| e.to_string())?;
            Ok(usize::try_from(count).unwrap_or(MIGRATIONS.len()))
        }
        _ => Ok(MIGRATIONS.len()),
    }
}

async fn platform_has_owner(storage: &D1WasmStorage) -> Result<bool, String> {
    let mut stream = storage
        .query("SELECT COUNT(*) AS cnt FROM super_admin", &[])
        .await
        .map_err(|e| format!("super_admin lookup failed: {e}"))?;
    match stream.next().await {
        Some(Ok(row)) => {
            let count: i64 = row
                .get_by_name("cnt")
                .map_err(|e| format!("super_admin count read failed: {e}"))?;
            Ok(count > 0)
        }
        Some(Err(e)) => Err(format!("super_admin row read failed: {e}")),
        None => Ok(false),
    }
}

fn now_millis(ctx: &Ctx) -> i64 {
    ctx.clock()
        .wall_now()
        .duration_since(foundation_context::SystemTime::UNIX_EPOCH)
        .map(|d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX))
        .unwrap_or(0)
}

// ===========================================================================
// HTTP Bridge Helpers
// ===========================================================================

fn html_response(body: &str, status: u16) -> web_sys::Response {
    let init = web_sys::ResponseInit::new();
    init.set_status(status);
    let headers = web_sys::Headers::new().unwrap();
    headers
        .set("Content-Type", "text/html; charset=utf-8")
        .unwrap();
    init.set_headers(&headers);
    web_sys::Response::new_with_opt_str_and_init(Some(body), &init).unwrap()
}

fn redirect_response(location: &str) -> web_sys::Response {
    let init = web_sys::ResponseInit::new();
    init.set_status(302);
    let headers = web_sys::Headers::new().unwrap();
    headers.set("Location", location).unwrap();
    init.set_headers(&headers);
    web_sys::Response::new_with_opt_str_and_init(Some(""), &init).unwrap()
}

fn handler_response_to_web(resp: HandlerResponse) -> web_sys::Response {
    if matches!(resp.status, 301 | 302 | 303 | 307 | 308) {
        let init = web_sys::ResponseInit::new();
        init.set_status(resp.status);
        let headers = web_sys::Headers::new().unwrap();
        for (name, value) in &resp.headers {
            let _ = headers.append(name, value);
        }
        init.set_headers(&headers);
        return web_sys::Response::new_with_opt_str_and_init(Some(""), &init).unwrap();
    }
    json_response_with_headers(&resp.body, resp.status, &resp.headers)
}

fn json_response(body: &serde_json::Value, status: u16) -> web_sys::Response {
    json_response_with_headers(body, status, &[])
}

fn json_response_with_headers(
    body: &serde_json::Value,
    status: u16,
    extra_headers: &[(String, String)],
) -> web_sys::Response {
    let init = web_sys::ResponseInit::new();
    init.set_status(status);
    let headers = web_sys::Headers::new().unwrap();
    headers.set("Content-Type", "application/json").unwrap();
    for (name, value) in extra_headers {
        if name.eq_ignore_ascii_case("content-type") {
            let _ = headers.set(name, value);
        } else {
            let _ = headers.append(name, value);
        }
    }
    init.set_headers(&headers);
    let serialized = serde_json::to_string(body).unwrap_or_else(|_| "{}".to_string());
    web_sys::Response::new_with_opt_str_and_init(Some(&serialized), &init).unwrap()
}

fn idp_error_to_response(err: IdpError) -> web_sys::Response {
    match err {
        IdpError::BadRequest(msg) => json_response(
            &serde_json::json!({ "error": "bad_request", "error_description": msg }),
            400,
        ),
        IdpError::Unauthorized(msg) => json_response(
            &serde_json::json!({ "error": "invalid_token", "error_description": msg }),
            401,
        ),
        IdpError::Forbidden(msg) => json_response(
            &serde_json::json!({ "error": "forbidden", "error_description": msg }),
            403,
        ),
        IdpError::NotFound(msg) => json_response(
            &serde_json::json!({ "error": "not_found", "error_description": msg }),
            404,
        ),
        IdpError::Conflict(msg) => json_response(
            &serde_json::json!({ "error": "conflict", "error_description": msg }),
            409,
        ),
        IdpError::PayloadTooLarge(limit) => json_response(
            &serde_json::json!({
                "error": "payload_too_large",
                "error_description": format!("Request body larger than {limit} bytes"),
            }),
            413,
        ),
        IdpError::Locked(ts) => json_response_with_headers(
            &serde_json::json!({
                "error": "account_locked",
                "error_description": format!("Account locked until {ts}"),
            }),
            423,
            &[("x-retry-not-before".to_string(), ts.to_string())],
        ),
        IdpError::TooManyRequests(ts) => json_response_with_headers(
            &serde_json::json!({
                "error": "too_many_requests",
                "error_description": format!("Retry after {ts}"),
            }),
            429,
            &[("x-retry-not-before".to_string(), ts.to_string())],
        ),
        IdpError::Internal(msg) => json_response(
            &serde_json::json!({ "error": "server_error", "error_description": msg }),
            500,
        ),
        IdpError::AuditUnavailable(msg) => json_response(
            &serde_json::json!({ "error": "audit_unavailable", "error_description": msg }),
            503,
        ),
        IdpError::ServiceUnavailable(msg) => json_response(
            &serde_json::json!({ "error": "service_unavailable", "error_description": msg }),
            503,
        ),
    }
}

async fn read_body_text(req: &web_sys::Request) -> String {
    let Ok(promise) = req.text() else {
        return String::new();
    };
    match JsFuture::from(promise).await {
        Ok(val) => val.as_string().unwrap_or_default(),
        Err(_) => String::new(),
    }
}

fn extract_cookie_token(req: &web_sys::Request, cookie_name: &str) -> Option<String> {
    let header = req.headers().get("Cookie").ok().flatten()?;
    let prefix = format!("{cookie_name}=");
    for part in header.split(';') {
        let trimmed = part.trim();
        if let Some(val) = trimmed.strip_prefix(&prefix) {
            let token = val.trim();
            if !token.is_empty() {
                return Some(token.to_string());
            }
        }
    }
    None
}

async fn to_simple_request(
    req: &web_sys::Request,
    req_url: &Url,
    max_body_bytes: usize,
) -> Result<SimpleIncomingRequest, IdpError> {
    let method = SimpleMethod::from(req.method());
    let path_and_query = match req_url.query() {
        Some(q) if !q.is_empty() => format!("{}?{q}", req_url.path()),
        _ => req_url.path().to_string(),
    };

    let entries = js_sys::Array::from(&req.headers().entries());
    let mut headers: BTreeMap<SimpleHeader, Vec<String>> = BTreeMap::new();
    for entry in entries.iter() {
        let pair = js_sys::Array::from(&entry);
        if let (Some(key), Some(val)) = (pair.get(0).as_string(), pair.get(1).as_string()) {
            headers
                .entry(SimpleHeader::from(key))
                .or_default()
                .push(val);
        }
    }

    let body = if matches!(method, SimpleMethod::GET | SimpleMethod::HEAD) {
        None
    } else {
        let text = read_body_text(req).await;
        if text.len() > max_body_bytes {
            return Err(IdpError::PayloadTooLarge(max_body_bytes));
        }
        if text.is_empty() {
            None
        } else {
            Some(SendSafeBody::Bytes(text.into_bytes()))
        }
    };

    let request_uri = Uri::parse(&path_and_query)
        .map_err(|e| IdpError::BadRequest(format!("Invalid URI: {e}")))?;

    Ok(SimpleIncomingRequest {
        proto: Proto::HTTP11,
        request_uri,
        request_url: SimpleUrl::url_with_query(&path_and_query),
        body,
        body_readiness: None,
        headers,
        method,
        extensions: None,
        connection: Arc::new(ConnectionContext::default()),
    })
}

fn is_idp_path(path: &str) -> bool {
    path.starts_with("/.well-known/")
        || path.starts_with("/oidc/")
        || path.starts_with("/idp/")
        || path.starts_with("/auth/v1/")
}

// ===========================================================================
// Demo Helper Route Handlers
// ===========================================================================

fn handle_demo_health(app: &LazyApp, email_binding_configured: bool) -> web_sys::Response {
    json_response(
        &serde_json::json!({
            "status": "ok",
            "issuer": app.issuer_url,
            "migrations_applied": app.migrations_applied,
            "database": "d1",
            "email_binding_configured": email_binding_configured,
            "email_from": app.email_from,
            "setup_secret_configured": app.setup_secret_configured,
            "owner_email_configured": app.owner_email_configured,
        }),
        200,
    )
}

async fn handle_demo_outbox(app: &LazyApp, req: &web_sys::Request) -> web_sys::Response {
    let Some((user_id, _, _)) = current_session_user(app, req).await else {
        return json_response(
            &serde_json::json!({
                "error": "invalid_token",
                "error_description": "Authentication required",
            }),
            401,
        );
    };

    let super_admin = match is_super_admin(app.storage.as_ref(), &user_id).await {
        Ok(flag) => flag,
        Err(e) => {
            return json_response(
                &serde_json::json!({
                    "error": "server_error",
                    "error_description": format!("SuperAdmin check failed: {e}"),
                }),
                500,
            );
        }
    };
    if !super_admin {
        return json_response(
            &serde_json::json!({
                "error": "forbidden",
                "error_description": "SuperAdmin access required",
            }),
            403,
        );
    }

    let stream = match app
        .storage
        .query(
            "SELECT id, recipient, subject, text_body, html_body, delivery_status, delivery_error, created_at \
             FROM demo_outbox ORDER BY created_at DESC, id DESC LIMIT 50",
            &[],
        )
        .await
    {
        Ok(s) => s,
        Err(e) => {
            return json_response(
                &serde_json::json!({ "error": format!("outbox query failed: {e}") }),
                500,
            );
        }
    };

    let rows = match stream.collect_all().await {
        Ok(r) => r,
        Err(e) => {
            return json_response(
                &serde_json::json!({ "error": format!("outbox read failed: {e}") }),
                500,
            );
        }
    };

    let emails: Vec<serde_json::Value> = rows
        .iter()
        .map(|row| {
            serde_json::json!({
                "id": row.get_by_name::<String>("id").unwrap_or_default(),
                "recipient": row.get_by_name::<String>("recipient").unwrap_or_default(),
                "subject": row.get_by_name::<String>("subject").unwrap_or_default(),
                "text_body": row.get_by_name::<String>("text_body").unwrap_or_default(),
                "html_body": row.get_by_name::<Option<String>>("html_body").ok().flatten(),
                "delivery_status": row
                    .get_by_name::<Option<String>>("delivery_status")
                    .ok()
                    .flatten()
                    .unwrap_or_else(|| "captured".to_string()),
                "delivery_error": row.get_by_name::<Option<String>>("delivery_error").ok().flatten(),
                "created_at": row.get_by_name::<i64>("created_at").unwrap_or(0),
            })
        })
        .collect();

    json_response(&serde_json::json!({ "emails": emails }), 200)
}

async fn handle_demo_audit(app: &LazyApp, req: &web_sys::Request) -> web_sys::Response {
    if current_session_user(app, req).await.is_none() {
        return json_response(
            &serde_json::json!({
                "error": "invalid_token",
                "error_description": "Authentication required",
            }),
            401,
        );
    }

    let stream = match app
        .storage
        .query(
            "SELECT id, user_id, action, resource_type, resource_id, changes, created_at \
             FROM audit_logs ORDER BY created_at DESC, id DESC LIMIT 50",
            &[],
        )
        .await
    {
        Ok(s) => s,
        Err(e) => {
            return json_response(
                &serde_json::json!({ "error": format!("audit query failed: {e}") }),
                500,
            );
        }
    };

    let rows = match stream.collect_all().await {
        Ok(r) => r,
        Err(e) => {
            return json_response(
                &serde_json::json!({ "error": format!("audit read failed: {e}") }),
                500,
            );
        }
    };

    let logs: Vec<serde_json::Value> = rows
        .iter()
        .map(|row| {
            let changes_raw = row.get_by_name::<String>("changes").unwrap_or_default();
            let changes_val = serde_json::from_str::<serde_json::Value>(&changes_raw)
                .unwrap_or(serde_json::Value::String(changes_raw));
            serde_json::json!({
                "id": row.get_by_name::<String>("id").unwrap_or_default(),
                "user_id": row.get_by_name::<Option<String>>("user_id").ok().flatten(),
                "action": row.get_by_name::<String>("action").unwrap_or_default(),
                "resource_type": row.get_by_name::<String>("resource_type").unwrap_or_default(),
                "resource_id": row.get_by_name::<Option<String>>("resource_id").ok().flatten(),
                "changes": changes_val,
                "created_at": row.get_by_name::<i64>("created_at").unwrap_or(0),
            })
        })
        .collect();

    json_response(&serde_json::json!({ "logs": logs }), 200)
}

async fn current_session_user_record(app: &LazyApp, req: &web_sys::Request) -> Option<User> {
    let cookie_name = app.session_service.token_cookie_name();
    let token = extract_cookie_token(req, cookie_name)?;
    let session = app
        .session_service
        .get_session(&token)
        .await
        .ok()
        .flatten()?;
    let user = storage::find_user_by_id(app.storage.as_ref(), &session.user_id)
        .await
        .ok()
        .flatten()?;
    if user.is_deleted() || user.is_disabled() {
        return None;
    }
    Some(user)
}

async fn current_session_user(
    app: &LazyApp,
    req: &web_sys::Request,
) -> Option<(String, String, Option<String>)> {
    let user = current_session_user_record(app, req).await?;
    Some((user.id, user.email, user.username))
}

async fn handle_demo_me(app: &LazyApp, req: &web_sys::Request) -> web_sys::Response {
    let Some(user) = current_session_user_record(app, req).await else {
        return json_response(
            &serde_json::json!({
                "authenticated": false,
                "user_id": null,
                "email": null,
                "username": null,
                "has_password": false,
                "is_super_admin": false,
                "role": null,
                "memberships": [],
            }),
            200,
        );
    };
    let has_password = user.has_password();
    let (user_id, email, username) = (user.id, user.email, user.username);

    let super_admin = is_super_admin(app.storage.as_ref(), &user_id)
        .await
        .unwrap_or(false);

    // Load tenant memberships for both direct user IDs and linked local tenant accounts.
    let memberships = load_user_memberships(app.storage.as_ref(), &user_id).await;
    let role = if super_admin {
        "super_admin".to_string()
    } else if let Some(first) = memberships.first() {
        first
            .get("role")
            .and_then(|v| v.as_str())
            .unwrap_or("user")
            .to_string()
    } else {
        "user".to_string()
    };

    json_response(
        &serde_json::json!({
            "authenticated": true,
            "user_id": user_id,
            "email": email,
            "username": username,
            "has_password": has_password,
            "is_super_admin": super_admin,
            "role": role,
            "memberships": memberships,
        }),
        200,
    )
}

async fn load_user_memberships(
    storage: &D1WasmStorage,
    main_user_id: &str,
) -> Vec<serde_json::Value> {
    let sql = "SELECT tm.tenant_id, tm.account_id, tm.role, tm.state \
               FROM tenant_memberships tm \
               WHERE tm.account_id = ? \
                  OR EXISTS ( \
                      SELECT 1 FROM tenant_user_links tul \
                      WHERE tul.main_user_id = ? \
                        AND tul.tenant_id = tm.tenant_id \
                        AND tul.local_account_id = tm.account_id \
                  ) \
               ORDER BY tm.tenant_id ASC";
    let Ok(stream) = storage
        .query(
            sql,
            &[
                DataValue::Text(main_user_id.to_string()),
                DataValue::Text(main_user_id.to_string()),
            ],
        )
        .await
    else {
        return Vec::new();
    };
    let Ok(rows) = stream.collect_all().await else {
        return Vec::new();
    };
    rows.iter()
        .map(|row| {
            serde_json::json!({
                "tenant_id": row.get_by_name::<String>("tenant_id").unwrap_or_default(),
                "account_id": row.get_by_name::<String>("account_id").unwrap_or_default(),
                "role": row.get_by_name::<String>("role").unwrap_or_default(),
                "state": row.get_by_name::<String>("state").unwrap_or_default(),
            })
        })
        .collect()
}

async fn handle_demo_users(app: &LazyApp, req: &web_sys::Request) -> web_sys::Response {
    if current_session_user(app, req).await.is_none() {
        return json_response(
            &serde_json::json!({
                "error": "invalid_token",
                "error_description": "Authentication required",
            }),
            401,
        );
    }

    let Ok(stream) = app
        .storage
        .query(
            "SELECT id, email, username FROM users \
             WHERE deleted_at IS NULL OR deleted_at = 0 \
             ORDER BY created_at DESC LIMIT 50",
            &[],
        )
        .await
    else {
        return json_response(&serde_json::json!({ "users": [] }), 200);
    };
    let rows = stream.collect_all().await.unwrap_or_default();
    let users: Vec<serde_json::Value> = rows
        .iter()
        .map(|row| {
            serde_json::json!({
                "id": row.get_by_name::<String>("id").unwrap_or_default(),
                "email": row.get_by_name::<String>("email").unwrap_or_default(),
                "username": row.get_by_name::<Option<String>>("username").ok().flatten(),
            })
        })
        .collect();
    json_response(&serde_json::json!({ "users": users }), 200)
}

#[derive(Debug, Deserialize)]
struct GrantReportRequest {
    account_id: Option<String>,
    report: String,
}

async fn handle_demo_grant_report(
    app: &LazyApp,
    req: &web_sys::Request,
    path: &str,
) -> web_sys::Response {
    let Some((caller_id, _, _)) = current_session_user(app, req).await else {
        return json_response(
            &serde_json::json!({ "error": "authentication required" }),
            401,
        );
    };

    let tenant_id_str = path
        .strip_prefix("/api/demo/tenants/")
        .and_then(|rest| rest.strip_suffix("/grant-report"))
        .unwrap_or("");
    if tenant_id_str.is_empty() || tenant_id_str.contains('/') {
        return json_response(&serde_json::json!({ "error": "missing tenant_id" }), 400);
    }
    let tenant_id = TenantId::new(tenant_id_str);

    let super_admin = is_super_admin(app.storage.as_ref(), &caller_id)
        .await
        .unwrap_or(false);
    let tenant_admin = is_tenant_action_allowed(
        app.storage.as_ref(),
        &tenant_id,
        &AccountId::new(&caller_id),
        "tenant_admin",
    )
    .await
    .unwrap_or(false);
    if !super_admin && !tenant_admin {
        return json_response(
            &serde_json::json!({ "error": "SuperAdmin or tenant administrator required" }),
            403,
        );
    }

    let body_text = read_body_text(req).await;
    let payload: GrantReportRequest = match serde_json::from_str(&body_text) {
        Ok(p) => p,
        Err(e) => {
            return json_response(
                &serde_json::json!({ "error": format!("Invalid JSON: {e}") }),
                400,
            );
        }
    };
    let report = payload.report.trim().to_ascii_lowercase();
    if report != "sales" && report != "payroll" {
        return json_response(
            &serde_json::json!({ "error": "report must be 'sales' or 'payroll'" }),
            400,
        );
    }

    let target_account_id = payload.account_id.unwrap_or(caller_id);
    let account_id = AccountId::new(&target_account_id);
    let version = now_millis(&app.ctx).to_string();

    if let Err(err) = grant_report_permission(
        app.storage.as_ref(),
        &tenant_id,
        &account_id,
        &report,
        &version,
    )
    .await
    {
        return json_response(
            &serde_json::json!({ "error": format!("failed to grant report permission: {err}") }),
            500,
        );
    }

    json_response(
        &serde_json::json!({
            "tenant_id": tenant_id.as_str(),
            "account_id": account_id.as_str(),
            "report": report,
            "status": "granted",
        }),
        200,
    )
}

#[derive(Debug, Deserialize)]
struct PasskeyRegisterStartBody {
    email: String,
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    invitation_token: Option<String>,
}

#[derive(Debug, Deserialize)]
struct EmailRegisterBody {
    email: String,
    #[serde(default)]
    invitation_token: Option<String>,
}

#[derive(Debug, Clone)]
struct ValidPendingInvitation {
    id: String,
    tenant_id: String,
    recipient_email: String,
    target_role: String,
}

fn hex_sha256(input: &str) -> String {
    let digest = Sha256::digest(input.as_bytes());
    let mut out = String::with_capacity(64);
    for byte in digest {
        use std::fmt::Write as _;
        let _ = write!(&mut out, "{byte:02x}");
    }
    out
}

async fn lookup_pending_invitation(
    app: &LazyApp,
    raw_token: &str,
) -> Result<Option<ValidPendingInvitation>, String> {
    let trimmed = raw_token.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    let token_hash = hex_sha256(trimmed);
    let now = now_millis(&app.ctx);
    let mut stream = app
        .storage
        .query(
            "SELECT id, tenant_id, recipient_email, target_role \
             FROM tenant_invitations \
             WHERE proof_token_hash = ? AND state = 'pending' AND expires_at > ? \
             LIMIT 1",
            &[DataValue::Text(token_hash), DataValue::Integer(now)],
        )
        .await
        .map_err(|e| format!("invitation lookup failed: {e}"))?;
    match stream.next().await {
        Some(Ok(row)) => Ok(Some(ValidPendingInvitation {
            id: row.get_by_name("id").unwrap_or_default(),
            tenant_id: row.get_by_name("tenant_id").unwrap_or_default(),
            recipient_email: row.get_by_name("recipient_email").unwrap_or_default(),
            target_role: row.get_by_name("target_role").unwrap_or_default(),
        })),
        Some(Err(e)) => Err(format!("invitation row read failed: {e}")),
        None => Ok(None),
    }
}

async fn consume_pending_invitation(
    app: &LazyApp,
    inv: &ValidPendingInvitation,
    user_id: &str,
) -> Result<(), String> {
    let now = now_millis(&app.ctx);
    app.storage
        .execute(
            "UPDATE tenant_invitations \
             SET state = 'accepted', account_id = ?, accepted_at = ? \
             WHERE id = ? AND state = 'pending'",
            &[
                DataValue::Text(user_id.to_string()),
                DataValue::Integer(now),
                DataValue::Text(inv.id.clone()),
            ],
        )
        .await
        .map_err(|e| format!("failed to accept invitation: {e}"))?;

    app.storage
        .execute(
            "INSERT INTO tenant_memberships (tenant_id, account_id, email, role, state, created_at, updated_at) \
             VALUES (?, ?, ?, ?, 'active', ?, ?) \
             ON CONFLICT(tenant_id, account_id) DO UPDATE SET state = 'active', updated_at = excluded.updated_at",
            &[
                DataValue::Text(inv.tenant_id.clone()),
                DataValue::Text(user_id.to_string()),
                DataValue::Text(inv.recipient_email.clone()),
                DataValue::Text(inv.target_role.clone()),
                DataValue::Integer(now),
                DataValue::Integer(now),
            ],
        )
        .await
        .map_err(|e| format!("failed to activate tenant membership: {e}"))?;

    Ok(())
}

async fn is_super_admin_caller(app: &LazyApp, req: &web_sys::Request) -> bool {
    let Some((user_id, _, _)) = current_session_user(app, req).await else {
        return false;
    };
    is_super_admin(app.storage.as_ref(), &user_id)
        .await
        .unwrap_or(false)
}

async fn authorize_registration_admission(
    app: &LazyApp,
    req: &web_sys::Request,
    email: &str,
    body_token: Option<&str>,
) -> Result<Option<ValidPendingInvitation>, web_sys::Response> {
    let has_owner = match platform_has_owner(app.storage.as_ref()).await {
        Ok(flag) => flag,
        Err(err) => {
            log::error!("Ownership check failed during registration: {err}");
            return Err(json_response(
                &serde_json::json!({
                    "error": "service_unavailable",
                    "error_description": "Cannot confirm platform ownership state.",
                }),
                503,
            ));
        }
    };

    if !has_owner {
        return Ok(None);
    }

    if is_super_admin_caller(app, req).await {
        return Ok(None);
    }

    let header_token = req
        .headers()
        .get("X-Invitation-Token")
        .ok()
        .flatten()
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty());
    let raw_token = body_token
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned)
        .or(header_token);

    let Some(token) = raw_token else {
        return Err(json_response(
            &serde_json::json!({
                "error": "invitation_required",
                "error_description": "An invitation token is required to create a new account on this platform.",
            }),
            403,
        ));
    };

    let inv = match lookup_pending_invitation(app, &token).await {
        Ok(Some(found)) => found,
        Ok(None) => {
            return Err(json_response(
                &serde_json::json!({
                    "error": "invitation_required",
                    "error_description": "Invitation token is invalid or expired.",
                }),
                403,
            ));
        }
        Err(err) => {
            return Err(json_response(
                &serde_json::json!({
                    "error": "server_error",
                    "error_description": err,
                }),
                500,
            ));
        }
    };

    if !inv.recipient_email.eq_ignore_ascii_case(email) {
        return Err(json_response(
            &serde_json::json!({
                "error": "invitation_required",
                "error_description": "Invitation token does not match the supplied email address.",
            }),
            403,
        ));
    }

    Ok(Some(inv))
}

async fn handle_demo_invitation_verify(app: &LazyApp, req_url: &Url) -> web_sys::Response {
    let raw_token = req_url
        .query_pairs()
        .find(|(k, _)| k == "token" || k == "invite")
        .map(|(_, v)| v.into_owned())
        .unwrap_or_default();

    match lookup_pending_invitation(app, &raw_token).await {
        Ok(Some(inv)) => json_response(
            &serde_json::json!({
                "valid": true,
                "invitation_id": inv.id,
                "tenant_id": inv.tenant_id,
                "email": inv.recipient_email,
                "role": inv.target_role,
            }),
            200,
        ),
        Ok(None) => json_response(
            &serde_json::json!({
                "valid": false,
                "error": "invitation_required",
                "error_description": "Invitation token is invalid or expired.",
            }),
            403,
        ),
        Err(err) => json_response(
            &serde_json::json!({
                "error": "server_error",
                "error_description": err,
            }),
            500,
        ),
    }
}

async fn handle_gated_user_register(
    app: &LazyApp,
    req: &web_sys::Request,
    req_url: &Url,
) -> web_sys::Response {
    let max_bytes = app.core.config().max_request_body_bytes;
    let body_text = read_body_text(req).await;
    if body_text.len() > max_bytes {
        return idp_error_to_response(IdpError::PayloadTooLarge(max_bytes));
    }

    let parsed_body: serde_json::Value = match serde_json::from_str(&body_text) {
        Ok(val) => val,
        Err(err) => {
            return json_response(
                &serde_json::json!({
                    "error": "bad_request",
                    "error_description": format!("Invalid JSON: {err}"),
                }),
                400,
            );
        }
    };

    let email = parsed_body
        .get("email")
        .and_then(serde_json::Value::as_str)
        .map(str::trim)
        .unwrap_or("");
    let body_token = parsed_body
        .get("invitation_token")
        .and_then(serde_json::Value::as_str);

    let pending_inv = match authorize_registration_admission(app, req, email, body_token).await {
        Ok(inv) => inv,
        Err(resp) => return resp,
    };

    let entries = js_sys::Array::from(&req.headers().entries());
    let mut headers: BTreeMap<SimpleHeader, Vec<String>> = BTreeMap::new();
    for entry in entries.iter() {
        let pair = js_sys::Array::from(&entry);
        if let (Some(key), Some(val)) = (pair.get(0).as_string(), pair.get(1).as_string()) {
            headers
                .entry(SimpleHeader::from(key))
                .or_default()
                .push(val);
        }
    }

    let target_path = "/auth/v1/users/register";
    let path_and_query = match req_url.query() {
        Some(q) if !q.is_empty() => format!("{target_path}?{q}"),
        _ => target_path.to_string(),
    };
    let request_uri = match Uri::parse(&path_and_query) {
        Ok(uri) => uri,
        Err(e) => return idp_error_to_response(IdpError::BadRequest(format!("Invalid URI: {e}"))),
    };

    let simple_req = SimpleIncomingRequest {
        proto: Proto::HTTP11,
        request_uri,
        request_url: SimpleUrl::url_with_query(&path_and_query),
        body: Some(SendSafeBody::Bytes(body_text.into_bytes())),
        body_readiness: None,
        headers,
        method: SimpleMethod::POST,
        extensions: None,
        connection: Arc::new(ConnectionContext::default()),
    };

    match app.core.dispatch(&app.ctx, &simple_req).await {
        Ok(HandlerResponse {
            status,
            body,
            headers,
        }) => {
            if status == 200 {
                if let (Some(inv), Some(new_user_id)) = (
                    pending_inv.as_ref(),
                    body.get("id").and_then(serde_json::Value::as_str),
                ) {
                    if let Err(err) = consume_pending_invitation(app, inv, new_user_id).await {
                        log::warn!("Failed to consume invitation after password register: {err}");
                    }
                }
            }
            json_response_with_headers(&body, status, &headers)
        }
        Err(err) => idp_error_to_response(err),
    }
}

#[derive(Debug, Deserialize)]
struct PasswordSetBody {
    #[serde(default)]
    current_password: Option<String>,
    password: String,
    #[serde(default)]
    confirm_password: Option<String>,
}

fn new_passwordless_user(ctx: &Ctx, email: &str) -> Result<User, String> {
    let env = ctx
        .require_env()
        .map_err(|e| format!("missing host context: {e}"))?;
    let id = env
        .entropy()
        .uuid_v4()
        .map_err(|e| format!("uuid generation failed: {e}"))?
        .to_string();
    let now = now_millis(ctx);
    Ok(User {
        id,
        email: email.to_string(),
        username: None,
        password_hash: None,
        email_verified: false,
        email_verified_at: None,
        created_at: now,
        updated_at: now,
        metadata: None,
        failed_login_attempts: 0,
        locked_until: None,
        deleted_at: None,
    })
}

async fn count_user_passkeys(storage: &D1WasmStorage, user_id: &str) -> Result<usize, String> {
    let mut stream = storage::find_passkeys_by_user(storage, user_id)
        .await
        .map_err(|e| format!("passkey lookup failed: {e}"))?;
    let mut count = 0usize;
    while let Some(item) = stream.next().await {
        item.map_err(|e| format!("passkey read failed: {e}"))?;
        count += 1;
    }
    Ok(count)
}

async fn handle_demo_passkey_register_start(
    app: &LazyApp,
    req: &web_sys::Request,
) -> web_sys::Response {
    let body_text = read_body_text(req).await;
    let payload: PasskeyRegisterStartBody = match serde_json::from_str(&body_text) {
        Ok(p) => p,
        Err(e) => {
            return json_response(
                &serde_json::json!({
                    "error": "bad_request",
                    "error_description": format!("Invalid JSON: {e}"),
                }),
                400,
            );
        }
    };

    let email = payload.email.trim().to_ascii_lowercase();
    if email.is_empty() || !email.contains('@') {
        return json_response(
            &serde_json::json!({
                "error": "bad_request",
                "error_description": "Enter a valid email address.",
            }),
            400,
        );
    }

    let caller = current_session_user_record(app, req).await;
    let mut pending_inv: Option<ValidPendingInvitation> = None;
    let user_id = match storage::find_user_by_email(app.storage.as_ref(), &email).await {
        Ok(Some(existing)) => {
            let is_same_caller = caller
                .as_ref()
                .is_some_and(|session_user| session_user.id == existing.id);
            let existing_passkeys = count_user_passkeys(app.storage.as_ref(), &existing.id)
                .await
                .unwrap_or(0);
            if !is_same_caller && (existing.has_password() || existing_passkeys > 0) {
                return json_response(
                    &serde_json::json!({
                        "error": "conflict",
                        "error_description": "An account with this email already exists. Sign in first, then add a passkey in Security.",
                    }),
                    409,
                );
            }
            if !is_same_caller {
                pending_inv = match authorize_registration_admission(
                    app,
                    req,
                    &email,
                    payload.invitation_token.as_deref(),
                )
                .await
                {
                    Ok(inv) => inv,
                    Err(resp) => return resp,
                };
            }
            existing.id
        }
        Ok(None) => {
            pending_inv = match authorize_registration_admission(
                app,
                req,
                &email,
                payload.invitation_token.as_deref(),
            )
            .await
            {
                Ok(inv) => inv,
                Err(resp) => return resp,
            };
            let user = match new_passwordless_user(&app.ctx, &email) {
                Ok(u) => u,
                Err(e) => {
                    return json_response(
                        &serde_json::json!({ "error": "server_error", "error_description": e }),
                        500,
                    );
                }
            };
            if let Err(e) = storage::create_user(app.storage.as_ref(), &user, &app.ctx).await {
                return json_response(
                    &serde_json::json!({
                        "error": "server_error",
                        "error_description": format!("Failed to create user: {e}"),
                    }),
                    500,
                );
            }
            user.id
        }
        Err(e) => {
            return json_response(
                &serde_json::json!({
                    "error": "server_error",
                    "error_description": format!("User lookup failed: {e}"),
                }),
                500,
            );
        }
    };

    if let Some(inv) = pending_inv.as_ref() {
        if let Err(err) = consume_pending_invitation(app, inv, &user_id).await {
            log::warn!("Failed to consume invitation after passkey register start: {err}");
        }
    }

    let options = match app.webauthn_service.register_start(&user_id, &email).await {
        Ok(opts) => opts,
        Err(e) => {
            return json_response(
                &serde_json::json!({
                    "error": "server_error",
                    "error_description": format!("Passkey start failed: {e}"),
                }),
                500,
            );
        }
    };

    let name = payload
        .name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("Passkey");

    json_response(
        &serde_json::json!({
            "session": options.session,
            "publicKey": options.public_key,
            "user_id": user_id,
            "email": email,
            "name": name,
        }),
        200,
    )
}

async fn handle_demo_passkey_register_finish(
    app: &LazyApp,
    req: &web_sys::Request,
) -> web_sys::Response {
    let body_text = read_body_text(req).await;
    let finish_req: WebAuthnRegisterFinishRequest = match serde_json::from_str(&body_text) {
        Ok(p) => p,
        Err(e) => {
            return json_response(
                &serde_json::json!({
                    "error": "bad_request",
                    "error_description": format!("Invalid JSON: {e}"),
                }),
                400,
            );
        }
    };

    let passkey = match app.webauthn_service.register_finish(&finish_req).await {
        Ok(pk) => pk,
        Err(e) => {
            return json_response(
                &serde_json::json!({
                    "error": "invalid_token",
                    "error_description": format!("Passkey verification failed: {e}"),
                }),
                401,
            );
        }
    };

    let (_session, cookies) = match app
        .session_service
        .create_session(&passkey.user_id, None, None)
        .await
    {
        Ok(pair) => pair,
        Err(e) => {
            return json_response(
                &serde_json::json!({
                    "error": "server_error",
                    "error_description": format!("Session creation failed: {e}"),
                }),
                500,
            );
        }
    };

    let extra_headers: Vec<(String, String)> = cookies
        .iter()
        .map(|cookie| ("Set-Cookie".to_string(), cookie.to_set_cookie_string()))
        .collect();

    json_response_with_headers(
        &serde_json::json!({
            "status": "authenticated",
            "user_id": passkey.user_id,
            "passkey_id": passkey.id,
            "name": passkey.name,
        }),
        200,
        &extra_headers,
    )
}

async fn handle_demo_email_register(app: &LazyApp, req: &web_sys::Request) -> web_sys::Response {
    let body_text = read_body_text(req).await;
    let payload: EmailRegisterBody = match serde_json::from_str(&body_text) {
        Ok(p) => p,
        Err(e) => {
            return json_response(
                &serde_json::json!({
                    "error": "bad_request",
                    "error_description": format!("Invalid JSON: {e}"),
                }),
                400,
            );
        }
    };

    let email = payload.email.trim().to_ascii_lowercase();
    if email.is_empty() || !email.contains('@') {
        return json_response(
            &serde_json::json!({
                "error": "bad_request",
                "error_description": "Enter a valid email address.",
            }),
            400,
        );
    }

    let pending_inv = match authorize_registration_admission(
        app,
        req,
        &email,
        payload.invitation_token.as_deref(),
    )
    .await
    {
        Ok(inv) => inv,
        Err(resp) => return resp,
    };

    let user_id = match storage::find_user_by_email(app.storage.as_ref(), &email).await {
        Ok(Some(existing)) => {
            let existing_passkeys = count_user_passkeys(app.storage.as_ref(), &existing.id)
                .await
                .unwrap_or(0);
            if existing.has_password() || existing_passkeys > 0 || existing.email_verified {
                return json_response(
                    &serde_json::json!({
                        "error": "conflict",
                        "error_description": "An account with this email already exists. Sign in instead.",
                    }),
                    409,
                );
            }
            existing.id
        }
        Ok(None) => {
            let user = match new_passwordless_user(&app.ctx, &email) {
                Ok(u) => u,
                Err(e) => {
                    return json_response(
                        &serde_json::json!({ "error": "server_error", "error_description": e }),
                        500,
                    );
                }
            };
            if let Err(e) = storage::create_user(app.storage.as_ref(), &user, &app.ctx).await {
                return json_response(
                    &serde_json::json!({
                        "error": "server_error",
                        "error_description": format!("Failed to create user: {e}"),
                    }),
                    500,
                );
            }
            user.id
        }
        Err(e) => {
            return json_response(
                &serde_json::json!({
                    "error": "server_error",
                    "error_description": format!("User lookup failed: {e}"),
                }),
                500,
            );
        }
    };

    if let Some(inv) = pending_inv.as_ref() {
        if let Err(err) = consume_pending_invitation(app, inv, &user_id).await {
            log::warn!("Failed to consume invitation after email register: {err}");
        }
    }

    json_response(
        &serde_json::json!({
            "status": "ready",
            "user_id": user_id,
            "email": email,
        }),
        200,
    )
}

async fn handle_demo_password_set(app: &LazyApp, req: &web_sys::Request) -> web_sys::Response {
    let Some(user) = current_session_user_record(app, req).await else {
        return json_response(
            &serde_json::json!({
                "error": "invalid_token",
                "error_description": "Sign in to update your password.",
            }),
            401,
        );
    };

    let body_text = read_body_text(req).await;
    let payload: PasswordSetBody = match serde_json::from_str(&body_text) {
        Ok(p) => p,
        Err(e) => {
            return json_response(
                &serde_json::json!({
                    "error": "bad_request",
                    "error_description": format!("Invalid JSON: {e}"),
                }),
                400,
            );
        }
    };

    if let Some(existing_hash) = user.password_hash.as_deref() {
        let current = payload.current_password.as_deref().unwrap_or("");
        if current.is_empty() {
            return json_response(
                &serde_json::json!({
                    "error": "bad_request",
                    "error_description": "Enter your current password.",
                }),
                400,
            );
        }
        match verify_password(existing_hash, current) {
            Ok(true) => {}
            Ok(false) => {
                return json_response(
                    &serde_json::json!({
                        "error": "invalid_token",
                        "error_description": "Current password is incorrect.",
                    }),
                    401,
                );
            }
            Err(e) => {
                return json_response(
                    &serde_json::json!({
                        "error": "server_error",
                        "error_description": format!("Password verification failed: {e}"),
                    }),
                    500,
                );
            }
        }
    }

    if let Some(confirm) = payload.confirm_password.as_deref() {
        if confirm != payload.password {
            return json_response(
                &serde_json::json!({
                    "error": "bad_request",
                    "error_description": "Password confirmation does not match.",
                }),
                400,
            );
        }
    }

    if let Err(violations) =
        validate_password(&payload.password, &app.core.config().password_policy)
    {
        return json_response(
            &serde_json::json!({
                "error": "bad_request",
                "error_description": violations.join(". "),
            }),
            400,
        );
    }

    let new_hash = match hash_password(&payload.password, &app.ctx) {
        Ok(h) => h,
        Err(e) => {
            return json_response(
                &serde_json::json!({
                    "error": "server_error",
                    "error_description": format!("Password hashing failed: {e}"),
                }),
                500,
            );
        }
    };

    if let Err(e) =
        storage::update_user_password(app.storage.as_ref(), &user.id, &new_hash, &app.ctx).await
    {
        return json_response(
            &serde_json::json!({
                "error": "server_error",
                "error_description": format!("Failed to update password: {e}"),
            }),
            500,
        );
    }

    json_response(
        &serde_json::json!({
            "status": "password_updated",
            "has_password": true,
        }),
        200,
    )
}

async fn handle_demo_passkeys(app: &LazyApp, req: &web_sys::Request) -> web_sys::Response {
    let Some((user_id, _, _)) = current_session_user(app, req).await else {
        return json_response(
            &serde_json::json!({
                "error": "invalid_token",
                "error_description": "Authentication required.",
            }),
            401,
        );
    };

    let mut stream = match storage::find_passkeys_by_user(app.storage.as_ref(), &user_id).await {
        Ok(s) => s,
        Err(e) => {
            return json_response(
                &serde_json::json!({
                    "error": "server_error",
                    "error_description": format!("Passkey list failed: {e}"),
                }),
                500,
            );
        }
    };

    let mut passkeys = Vec::new();
    while let Some(item) = stream.next().await {
        match item {
            Ok(pk) => passkeys.push(serde_json::json!({
                "id": pk.id,
                "name": pk.name,
                "counter": pk.counter,
                "created_at": pk.created_at,
                "last_used_at": pk.last_used_at,
            })),
            Err(e) => {
                return json_response(
                    &serde_json::json!({
                        "error": "server_error",
                        "error_description": format!("Passkey read failed: {e}"),
                    }),
                    500,
                );
            }
        }
    }

    json_response(&serde_json::json!({ "passkeys": passkeys }), 200)
}

async fn handle_demo_tenant_invitations(
    app: &LazyApp,
    req: &web_sys::Request,
    path: &str,
) -> web_sys::Response {
    let Some((caller_id, _, _)) = current_session_user(app, req).await else {
        return json_response(
            &serde_json::json!({ "error": "authentication required" }),
            401,
        );
    };

    let tenant_id_str = path
        .strip_prefix("/api/demo/tenants/")
        .and_then(|rest| rest.strip_suffix("/invitations"))
        .unwrap_or("");
    if tenant_id_str.is_empty() || tenant_id_str.contains('/') {
        return json_response(&serde_json::json!({ "error": "missing tenant_id" }), 400);
    }
    let tenant_id = TenantId::new(tenant_id_str);

    let super_admin = is_super_admin(app.storage.as_ref(), &caller_id)
        .await
        .unwrap_or(false);
    let tenant_admin = is_tenant_action_allowed(
        app.storage.as_ref(),
        &tenant_id,
        &AccountId::new(&caller_id),
        "tenant_admin",
    )
    .await
    .unwrap_or(false);
    if !super_admin && !tenant_admin {
        return json_response(
            &serde_json::json!({ "error": "SuperAdmin or tenant administrator required" }),
            403,
        );
    }

    let Ok(stream) = app
        .storage
        .query(
            "SELECT id, tenant_id, recipient_email, target_role, state, account_id, created_at, expires_at, accepted_at \
             FROM tenant_invitations WHERE tenant_id = ? ORDER BY created_at DESC LIMIT 50",
            &[DataValue::Text(tenant_id_str.to_string())],
        )
        .await
    else {
        return json_response(&serde_json::json!({ "invitations": [] }), 200);
    };
    let rows = stream.collect_all().await.unwrap_or_default();
    let invitations: Vec<serde_json::Value> = rows
        .iter()
        .map(|row| {
            serde_json::json!({
                "id": row.get_by_name::<String>("id").unwrap_or_default(),
                "tenant_id": row.get_by_name::<String>("tenant_id").unwrap_or_default(),
                "recipient_email": row.get_by_name::<String>("recipient_email").unwrap_or_default(),
                "target_role": row.get_by_name::<String>("target_role").unwrap_or_default(),
                "state": row.get_by_name::<String>("state").unwrap_or_default(),
                "account_id": row.get_by_name::<Option<String>>("account_id").ok().flatten(),
                "created_at": row.get_by_name::<i64>("created_at").unwrap_or(0),
                "expires_at": row.get_by_name::<i64>("expires_at").unwrap_or(0),
                "accepted_at": row.get_by_name::<Option<i64>>("accepted_at").ok().flatten(),
            })
        })
        .collect();

    json_response(&serde_json::json!({ "invitations": invitations }), 200)
}

// ===========================================================================
// Platform Owner Setup: Initial Email, Resend, Direct Claim, and Lockdown
// ===========================================================================

fn is_api_path(path: &str) -> bool {
    path.starts_with("/api/")
        || path.starts_with("/auth/")
        || path.starts_with("/oidc/")
        || path.starts_with("/idp/")
        || path.starts_with("/.well-known/")
}

fn is_ownership_path(path: &str) -> bool {
    path == "/auth/v1/platform/ownership" || path.starts_with("/auth/v1/platform/ownership/")
}

/// Compares two secrets in fixed time by comparing their SHA-256 digests.
fn constant_time_secret_eq(expected: &str, provided: &str) -> bool {
    if expected.is_empty() || provided.is_empty() {
        return false;
    }
    let expected_hash = Sha256::digest(expected.as_bytes());
    let provided_hash = Sha256::digest(provided.as_bytes());
    let mut diff = 0u8;
    for (a, b) in expected_hash.iter().zip(provided_hash.iter()) {
        diff |= a ^ b;
    }
    diff == 0
}

fn build_setup_link(issuer_url: &str, owner_email: &str) -> String {
    let encoded_email: String =
        url::form_urlencoded::byte_serialize(owner_email.as_bytes()).collect();
    format!(
        "{}/setup?email={encoded_email}",
        issuer_url.trim_end_matches('/')
    )
}

fn escape_html_attr(raw: &str) -> String {
    raw.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Sends the platform setup link email without any secret value.
async fn send_platform_setup_email(app: &LazyApp, owner_email: &str) -> Result<(), String> {
    let setup_url = build_setup_link(&app.issuer_url, owner_email);
    let safe_email = escape_html_attr(owner_email);
    let safe_url = escape_html_attr(&setup_url);

    let text_body = format!(
        "Your platform is ready for initial owner setup.\n\n\
         Accepted owner email: {owner_email}\n\n\
         Open this link and enter your setup secret to establish sole SuperAdmin ownership:\n\
         {setup_url}\n\n\
         For security, this email does not include your setup secret.\n"
    );
    let html_body = format!(
        "<p>Your platform is ready for initial owner setup.</p>\
         <p><strong>Accepted owner email:</strong> {safe_email}</p>\
         <p>Open the link below and enter your setup secret to establish sole SuperAdmin ownership:</p>\
         <p><a href=\"{safe_url}\">{safe_url}</a></p>\
         <p>For security, this email does not include your setup secret.</p>"
    );

    let message = EmailMessage::new(
        EmailAddress::new(app.email_from.clone()),
        [EmailAddress::new(owner_email.to_string())],
        "Complete Platform Owner Setup",
    )
    .with_text(text_body)
    .with_html(html_body);

    app.email_sender
        .send(&message, &app.ctx)
        .await
        .map_err(|err| format!("failed to send setup email: {err}"))?;
    Ok(())
}

/// Sends the initial platform setup email once on a fresh deployment.
async fn ensure_initial_setup_email_sent(app: &LazyApp) {
    let Some(owner_email) = app.owner_email.as_deref() else {
        return;
    };
    let marker = serde_json::json!({
        "recipient": owner_email,
        "sent_at": now_millis(&app.ctx),
    });
    match app
        .kv_store
        .insert_if_absent_async(SETUP_EMAIL_SENT_KEY, marker)
        .await
    {
        Ok(true) => {
            if let Err(err) = send_platform_setup_email(app, owner_email).await {
                log::warn!("Initial platform setup email send failed: {err}");
                let _ = app.kv_store.delete(SETUP_EMAIL_SENT_KEY).await;
            }
        }
        Ok(false) => {}
        Err(err) => {
            log::warn!("Failed to check initial setup email marker: {err}");
        }
    }
}

async fn handle_ownership_status(
    app: &LazyApp,
    req: &web_sys::Request,
    req_url: &Url,
) -> web_sys::Response {
    let max_bytes = app.core.config().max_request_body_bytes;
    let simple_req = match to_simple_request(req, req_url, max_bytes).await {
        Ok(r) => r,
        Err(err) => return idp_error_to_response(err),
    };
    match app.core.dispatch(&app.ctx, &simple_req).await {
        Ok(mut resp) => {
            if resp.status == 200 {
                let is_open = resp
                    .body
                    .get("state")
                    .and_then(serde_json::Value::as_str)
                    == Some("open");
                if is_open {
                    if let Some(obj) = resp.body.as_object_mut() {
                        obj.insert(
                            "owner_email".to_string(),
                            app.owner_email
                                .as_deref()
                                .map(|v| serde_json::Value::String(v.to_string()))
                                .unwrap_or(serde_json::Value::Null),
                        );
                        obj.insert(
                            "setup_secret_configured".to_string(),
                            serde_json::Value::Bool(app.setup_secret_configured),
                        );
                        obj.insert(
                            "owner_email_configured".to_string(),
                            serde_json::Value::Bool(app.owner_email_configured),
                        );
                    }
                }
            }
            handler_response_to_web(resp)
        }
        Err(err) => idp_error_to_response(err),
    }
}

async fn handle_resend_setup_email(app: &LazyApp, has_owner: bool) -> web_sys::Response {
    if has_owner {
        return json_response(
            &serde_json::json!({
                "error": "conflict",
                "error_description": "Platform ownership is already established.",
            }),
            409,
        );
    }

    let Some(owner_email) = app.owner_email.as_deref() else {
        return json_response(
            &serde_json::json!({
                "error": "service_unavailable",
                "error_description": MISSING_OWNER_EMAIL_MSG,
            }),
            503,
        );
    };

    if let Err(err) = send_platform_setup_email(app, owner_email).await {
        log::error!("Resend platform setup email failed: {err}");
        return json_response(
            &serde_json::json!({
                "error": "service_unavailable",
                "error_description": "Could not send setup email.",
            }),
            503,
        );
    }

    let marker = serde_json::json!({
        "recipient": owner_email,
        "sent_at": now_millis(&app.ctx),
    });
    let _ = app
        .kv_store
        .insert_if_absent_async(SETUP_EMAIL_SENT_KEY, marker)
        .await;

    json_response(
        &serde_json::json!({
            "status": "setup_email_sent",
            "recipient": owner_email,
        }),
        202,
    )
}

#[derive(Debug, Deserialize)]
struct DirectOwnershipSetupRequest {
    secret: String,
    #[serde(default)]
    email: Option<String>,
}

async fn handle_direct_ownership_setup(
    app: &LazyApp,
    has_owner: bool,
    body_text: &str,
) -> web_sys::Response {
    if has_owner {
        return json_response(
            &serde_json::json!({
                "error": "conflict",
                "error_description": "Platform ownership is already established.",
            }),
            409,
        );
    }

    let Some(configured_secret) = app.setup_secret.as_deref() else {
        return json_response(
            &serde_json::json!({
                "error": "service_unavailable",
                "error_description": MISSING_SETUP_SECRET_MSG,
            }),
            503,
        );
    };

    let Some(owner_email) = app.owner_email.as_deref() else {
        return json_response(
            &serde_json::json!({
                "error": "service_unavailable",
                "error_description": MISSING_OWNER_EMAIL_MSG,
            }),
            503,
        );
    };

    let payload: DirectOwnershipSetupRequest = match serde_json::from_str(body_text) {
        Ok(p) => p,
        Err(e) => {
            return json_response(
                &serde_json::json!({
                    "error": "bad_request",
                    "error_description": format!("Invalid JSON: {e}"),
                }),
                400,
            );
        }
    };

    if payload.secret.is_empty() {
        return json_response(
            &serde_json::json!({
                "error": "bad_request",
                "error_description": "Enter your setup secret.",
            }),
            400,
        );
    }

    if let Some(provided_email) = payload
        .email
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        if !provided_email.eq_ignore_ascii_case(owner_email) {
            return json_response(
                &serde_json::json!({
                    "error": "forbidden",
                    "error_description": "Email does not match the configured platform owner email.",
                }),
                403,
            );
        }
    }

    if !constant_time_secret_eq(configured_secret, &payload.secret) {
        return json_response(
            &serde_json::json!({
                "error": "forbidden",
                "error_description": "Setup secret is incorrect. Platform setup remains open.",
            }),
            403,
        );
    }

    let now = now_millis(&app.ctx);
    let owner_user_id = match storage::find_user_by_email(app.storage.as_ref(), owner_email).await {
        Ok(Some(existing)) => existing.id,
        Ok(None) => {
            let mut user = match new_passwordless_user(&app.ctx, owner_email) {
                Ok(u) => u,
                Err(e) => {
                    return json_response(
                        &serde_json::json!({
                            "error": "server_error",
                            "error_description": e,
                        }),
                        500,
                    );
                }
            };
            user.email_verified = true;
            user.email_verified_at = Some(now);
            if let Err(e) = storage::create_user(app.storage.as_ref(), &user, &app.ctx).await {
                return json_response(
                    &serde_json::json!({
                        "error": "server_error",
                        "error_description": format!("Failed to create owner user: {e}"),
                    }),
                    500,
                );
            }
            user.id
        }
        Err(e) => {
            return json_response(
                &serde_json::json!({
                    "error": "server_error",
                    "error_description": format!("Owner user lookup failed: {e}"),
                }),
                500,
            );
        }
    };

    let audit_id = match app.ctx.require_env() {
        Ok(env) => env.ids().next_id().to_string(),
        Err(e) => {
            return json_response(
                &serde_json::json!({
                    "error": "server_error",
                    "error_description": format!("Missing host context: {e}"),
                }),
                500,
            );
        }
    };

    let audit_record = AuditRecord {
        id: audit_id.clone(),
        actor_id: Some(owner_user_id.clone()),
        action: "platform.ownership_claim".to_string(),
        resource_type: "platform".to_string(),
        resource_id: Some("singleton".to_string()),
        ip_address: None,
        user_agent: None,
        metadata: serde_json::json!({
            "email": owner_email,
            "mode": "direct_secret",
        }),
        created_at: now,
        outcome: AuditOutcome::Pending,
        detail: None,
    };

    if let Err(err) = app.audit_sink.record_pending(&audit_record).await {
        return json_response(
            &serde_json::json!({
                "error": "audit_unavailable",
                "error_description": format!("Audit log unavailable: {err}"),
            }),
            503,
        );
    }

    let claimed = match app
        .storage
        .execute(
            "INSERT INTO super_admin (singleton, main_user_id, email, established_at) \
             VALUES (1, ?, ?, ?) ON CONFLICT(singleton) DO NOTHING",
            &[
                DataValue::Text(owner_user_id.clone()),
                DataValue::Text(owner_email.to_string()),
                DataValue::Integer(now),
            ],
        )
        .await
    {
        Ok(rows) => rows,
        Err(err) => {
            let _ = app
                .audit_sink
                .mark_failed(&audit_id, &err.to_string())
                .await;
            return json_response(
                &serde_json::json!({
                    "error": "server_error",
                    "error_description": format!("Failed to establish SuperAdmin: {err}"),
                }),
                500,
            );
        }
    };

    if claimed != 1 {
        let _ = app
            .audit_sink
            .mark_failed(&audit_id, "ownership already closed")
            .await;
        return json_response(
            &serde_json::json!({
                "error": "conflict",
                "error_description": "Platform ownership is already established.",
            }),
            409,
        );
    }

    let _ = app.audit_sink.mark_succeeded(&audit_id, None).await;

    let (_session, cookies) = match app
        .session_service
        .create_session(&owner_user_id, None, None)
        .await
    {
        Ok(pair) => pair,
        Err(e) => {
            return json_response(
                &serde_json::json!({
                    "error": "server_error",
                    "error_description": format!("Session creation failed: {e}"),
                }),
                500,
            );
        }
    };

    let extra_headers: Vec<(String, String)> = cookies
        .iter()
        .map(|cookie| ("Set-Cookie".to_string(), cookie.to_set_cookie_string()))
        .collect();

    json_response_with_headers(
        &serde_json::json!({
            "status": "established",
            "owner": owner_user_id,
            "email": owner_email,
            "authenticated": true,
        }),
        200,
        &extra_headers,
    )
}

// ===========================================================================
// Worker Fetch Entry Point
// ===========================================================================

#[wasm_bindgen]
pub async fn fetch(req: web_sys::Request, env: worker::Env) -> web_sys::Response {
    console_error_panic_hook::set_once();
    console_log::init_with_level(log::Level::Info).ok();

    let send_email_binding = extract_send_email_binding(&env);
    let email_binding_configured = send_email_binding.is_some();
    let _send_email_guard = SendEmailBindingGuard::enter(send_email_binding);

    let req_url = match Url::parse(&req.url()) {
        Ok(u) => u,
        Err(e) => {
            return json_response(
                &serde_json::json!({ "error": format!("Invalid request URL: {e}") }),
                400,
            );
        }
    };

    let app = match get_or_init_app(&env, &req_url).await {
        Ok(a) => a,
        Err(e) => {
            log::error!("Worker init failed: {e}");
            return json_response(&serde_json::json!({ "error": e }), 500);
        }
    };

    let path = req_url.path();
    let method = req.method();

    let has_owner = match platform_has_owner(app.storage.as_ref()).await {
        Ok(flag) => flag,
        Err(err) => {
            log::error!("Ownership state check failed: {err}");
            return json_response(
                &serde_json::json!({
                    "error": "service_unavailable",
                    "error_description": "Cannot confirm platform ownership state.",
                }),
                503,
            );
        }
    };

    if !has_owner {
        ensure_initial_setup_email_sent(&app).await;

        if method == "GET" && matches!(path, "/api/demo/health" | "/health") {
            return handle_demo_health(&app, email_binding_configured);
        }
        if method == "GET" && path == "/setup" {
            return html_response(SETUP_HTML, 200);
        }
        if is_ownership_path(path) {
            if method == "GET" && path == "/auth/v1/platform/ownership" {
                return handle_ownership_status(&app, &req, &req_url).await;
            }
            if method == "POST" && path == "/auth/v1/platform/ownership/resend-setup-email" {
                return handle_resend_setup_email(&app, false).await;
            }
            if method == "POST" && path == "/auth/v1/platform/ownership/complete" {
                let body_text = read_body_text(&req).await;
                return handle_direct_ownership_setup(&app, false, &body_text).await;
            }
            if method == "POST" && path == "/auth/v1/platform/ownership/claim" {
                let body_text = read_body_text(&req).await;
                if let Ok(parsed) = serde_json::from_str::<serde_json::Value>(&body_text) {
                    if parsed.get("secret").is_some() && parsed.get("token").is_none() {
                        return handle_direct_ownership_setup(&app, false, &body_text).await;
                    }
                }
            }
            if method == "POST"
                && matches!(
                    path,
                    "/auth/v1/platform/ownership/start" | "/auth/v1/platform/ownership/claim"
                )
                && (!app.setup_secret_configured || !app.owner_email_configured)
            {
                let reason = if !app.setup_secret_configured {
                    MISSING_SETUP_SECRET_MSG
                } else {
                    MISSING_OWNER_EMAIL_MSG
                };
                return json_response(
                    &serde_json::json!({
                        "error": "service_unavailable",
                        "error_description": reason,
                    }),
                    503,
                );
            }
            let max_bytes = app.core.config().max_request_body_bytes;
            let simple_req = match to_simple_request(&req, &req_url, max_bytes).await {
                Ok(r) => r,
                Err(err) => return idp_error_to_response(err),
            };
            return match app.core.dispatch(&app.ctx, &simple_req).await {
                Ok(resp) => handler_response_to_web(resp),
                Err(err) => idp_error_to_response(err),
            };
        }

        if method == "GET" && !is_api_path(path) {
            return redirect_response("/setup");
        }

        return json_response(
            &serde_json::json!({
                "error": "platform_setup_required",
                "error_description": "Platform owner setup must be completed before accessing this endpoint.",
            }),
            403,
        );
    }

    if method == "GET" && matches!(path, "/" | "/setup" | "/login" | "/register" | "/dashboard") {
        if path == "/setup" {
            return if current_session_user(&app, &req).await.is_some() {
                redirect_response("/dashboard")
            } else {
                redirect_response("/login")
            };
        }
        if path == "/" {
            return if current_session_user(&app, &req).await.is_some() {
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
            return if current_session_user(&app, &req).await.is_some() {
                html_response(DASHBOARD_HTML, 200)
            } else {
                redirect_response("/login")
            };
        }
    }
    if method == "GET" && matches!(path, "/api/demo/health" | "/health") {
        return handle_demo_health(&app, email_binding_configured);
    }
    if method == "POST" && path == "/auth/v1/platform/ownership/resend-setup-email" {
        return handle_resend_setup_email(&app, true).await;
    }
    if method == "POST" && path == "/auth/v1/platform/ownership/complete" {
        return handle_direct_ownership_setup(&app, true, "").await;
    }
    if method == "GET" && path == "/api/demo/outbox" {
        return handle_demo_outbox(&app, &req).await;
    }
    if method == "GET" && path == "/api/demo/audit" {
        return handle_demo_audit(&app, &req).await;
    }
    if method == "GET" && path == "/api/demo/me" {
        return handle_demo_me(&app, &req).await;
    }
    if method == "GET" && path == "/api/demo/users" {
        return handle_demo_users(&app, &req).await;
    }
    if method == "GET" && path == "/api/demo/passkeys" {
        return handle_demo_passkeys(&app, &req).await;
    }
    if method == "GET" && path == "/api/demo/invitations/verify" {
        return handle_demo_invitation_verify(&app, &req_url).await;
    }
    if method == "POST" && path == "/api/demo/passkey-register/start" {
        return handle_demo_passkey_register_start(&app, &req).await;
    }
    if method == "POST" && path == "/api/demo/passkey-register/finish" {
        return handle_demo_passkey_register_finish(&app, &req).await;
    }
    if method == "POST" && path == "/api/demo/email-register" {
        return handle_demo_email_register(&app, &req).await;
    }
    if method == "POST" && path == "/api/demo/password/set" {
        return handle_demo_password_set(&app, &req).await;
    }
    if method == "GET" && path.starts_with("/api/demo/tenants/") && path.ends_with("/invitations") {
        return handle_demo_tenant_invitations(&app, &req, path).await;
    }
    if method == "POST" && path.starts_with("/api/demo/tenants/") && path.ends_with("/grant-report")
    {
        return handle_demo_grant_report(&app, &req, path).await;
    }

    if method == "GET" && path == "/auth/v1/magic-link/verify" {
        if let Some(raw_token) = req_url
            .query_pairs()
            .find(|(k, _)| k == "token")
            .map(|(_, v)| v.into_owned())
            .filter(|t| !t.trim().is_empty())
        {
            let encoded =
                url::form_urlencoded::byte_serialize(raw_token.as_bytes()).collect::<String>();
            return redirect_response(&format!("/login?magic_token={encoded}"));
        }
    }

    if method == "POST" && matches!(path, "/auth/v1/users/register" | "/auth/v1/register") {
        return handle_gated_user_register(&app, &req, &req_url).await;
    }

    if is_idp_path(path) {
        let max_bytes = app.core.config().max_request_body_bytes;
        let simple_req = match to_simple_request(&req, &req_url, max_bytes).await {
            Ok(r) => r,
            Err(err) => return idp_error_to_response(err),
        };
        return match app.core.dispatch(&app.ctx, &simple_req).await {
            Ok(resp) => handler_response_to_web(resp),
            Err(err) => idp_error_to_response(err),
        };
    }

    json_response(
        &serde_json::json!({
            "error": "not_found",
            "error_description": format!("Unknown endpoint: {path}"),
        }),
        404,
    )
}
