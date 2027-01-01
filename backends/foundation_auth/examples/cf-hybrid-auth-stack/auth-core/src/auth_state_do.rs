//! SQLite-backed Durable Object for ephemeral authentication state.
//!
//! [`AuthStateDo`] stores pending Open Authorization (OAuth) and OpenID Connect
//! (OIDC) state, Proof Key for Code Exchange (PKCE) verifiers, authorization
//! codes, Multi-Factor Authentication (MFA) challenges, and Terms of Service
//! (ToS) challenges inside Durable Object SQLite storage. Single-use `take`
//! executes an atomic `DELETE ... RETURNING` statement so entries survive
//! Durable Object eviction and reject concurrent or replayed consumption.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use foundation_compact::SendWrapper;
use foundation_context::Ctx;
use foundation_db::core::errors::{StorageError, StorageResult};
use foundation_db::core::storage_provider::{
    AsyncListStream, DataValue, KeyValueStore, QueryStore as _,
};
use foundation_db::{DoSqlStore, WorkerDoSql};
use futures_lite::StreamExt;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use tracing::{debug, instrument, warn};
use worker::{durable_object, DurableObject, Env, Headers, Method, Request, RequestInit, Response, State};

/// Default Cloudflare Durable Object namespace binding for [`AuthStateDo`].
pub const AUTH_STATE_BINDING: &str = "AUTH_STATE";

/// Default singleton instance name for [`AuthStateDo`].
pub const AUTH_STATE_INSTANCE: &str = "auth-state-v1";

const CREATE_AUTH_STATE_TABLE_SQL: &str = "\
CREATE TABLE IF NOT EXISTS auth_state_entries (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL,
    expires_at_ms INTEGER NOT NULL DEFAULT 0,
    updated_at_ms INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_auth_state_expires ON auth_state_entries(expires_at_ms);";

#[derive(Deserialize)]
struct PutEntryRequest {
    value: String,
    #[serde(default)]
    ttl_ms: Option<i64>,
}

fn now_millis(ctx: &Ctx) -> i64 {
    foundation_compact::time::unix_millis(ctx.clock().wall_now())
}

fn json_response(body: &serde_json::Value, status: u16) -> worker::Result<Response> {
    let headers = Headers::new();
    headers.set("Content-Type", "application/json")?;
    let serialized = serde_json::to_string(body).unwrap_or_else(|_| "{}".to_string());
    Ok(Response::ok(serialized)?
        .with_status(status)
        .with_headers(headers))
}

/// SQLite-backed Durable Object for atomic ephemeral authentication state.
#[durable_object]
pub struct AuthStateDo {
    state: State,
    schema_ready: AtomicBool,
}

impl AuthStateDo {
    async fn open_store(&self) -> Result<DoSqlStore, String> {
        let sql = Arc::new(WorkerDoSql::new(self.state.storage().sql()));
        let store = DoSqlStore::new(sql, "auth_state");
        if !self.schema_ready.load(Ordering::Acquire) {
            store
                .execute_batch(CREATE_AUTH_STATE_TABLE_SQL)
                .await
                .map_err(|err| format!("AuthStateDo SQLite schema setup failed: {err}"))?;
            self.schema_ready.store(true, Ordering::Release);
        }
        Ok(store)
    }

    async fn handle_put(
        &self,
        store: &DoSqlStore,
        key: &str,
        body: &[u8],
        now_ms: i64,
    ) -> worker::Result<Response> {
        let payload: PutEntryRequest = match serde_json::from_slice(body) {
            Ok(parsed) => parsed,
            Err(err) => {
                return json_response(
                    &serde_json::json!({ "error": format!("invalid put payload: {err}") }),
                    400,
                );
            }
        };
        let expires_at_ms = match payload.ttl_ms {
            Some(ttl) if ttl > 0 => now_ms.saturating_add(ttl),
            _ => 0,
        };
        if let Err(err) = store
            .execute(
                "INSERT INTO auth_state_entries (key, value, expires_at_ms, updated_at_ms) \
                 VALUES (?, ?, ?, ?) \
                 ON CONFLICT(key) DO UPDATE SET \
                 value = excluded.value, \
                 expires_at_ms = excluded.expires_at_ms, \
                 updated_at_ms = excluded.updated_at_ms",
                &[
                    DataValue::Text(key.to_string()),
                    DataValue::Text(payload.value),
                    DataValue::Integer(expires_at_ms),
                    DataValue::Integer(now_ms),
                ],
            )
            .await
        {
            return json_response(&serde_json::json!({ "error": err.to_string() }), 500);
        }
        json_response(&serde_json::json!({ "stored": true }), 200)
    }

    async fn handle_get(
        &self,
        store: &DoSqlStore,
        key: &str,
        now_ms: i64,
    ) -> worker::Result<Response> {
        let mut stream = match store
            .query(
                "SELECT value, expires_at_ms FROM auth_state_entries WHERE key = ?",
                &[DataValue::Text(key.to_string())],
            )
            .await
        {
            Ok(s) => s,
            Err(err) => {
                return json_response(&serde_json::json!({ "error": err.to_string() }), 500);
            }
        };
        match stream.next().await {
            Some(Ok(row)) => {
                let value: String = row.get_by_name("value").unwrap_or_default();
                let expires_at_ms: i64 = row.get_by_name("expires_at_ms").unwrap_or(0);
                if expires_at_ms > 0 && expires_at_ms <= now_ms {
                    let _ = store
                        .execute(
                            "DELETE FROM auth_state_entries WHERE key = ?",
                            &[DataValue::Text(key.to_string())],
                        )
                        .await;
                    return json_response(&serde_json::json!({ "error": "expired" }), 404);
                }
                json_response(&serde_json::json!({ "value": value }), 200)
            }
            Some(Err(err)) => json_response(&serde_json::json!({ "error": err.to_string() }), 500),
            None => json_response(&serde_json::json!({ "error": "not_found" }), 404),
        }
    }

    async fn handle_take(
        &self,
        store: &DoSqlStore,
        key: &str,
        now_ms: i64,
    ) -> worker::Result<Response> {
        let mut stream = match store
            .query(
                "DELETE FROM auth_state_entries WHERE key = ? RETURNING value, expires_at_ms",
                &[DataValue::Text(key.to_string())],
            )
            .await
        {
            Ok(s) => s,
            Err(err) => {
                return json_response(&serde_json::json!({ "error": err.to_string() }), 500);
            }
        };
        match stream.next().await {
            Some(Ok(row)) => {
                let value: String = row.get_by_name("value").unwrap_or_default();
                let expires_at_ms: i64 = row.get_by_name("expires_at_ms").unwrap_or(0);
                if expires_at_ms > 0 && expires_at_ms <= now_ms {
                    return json_response(&serde_json::json!({ "error": "expired" }), 404);
                }
                json_response(&serde_json::json!({ "value": value }), 200)
            }
            Some(Err(err)) => json_response(&serde_json::json!({ "error": err.to_string() }), 500),
            None => json_response(&serde_json::json!({ "error": "not_found" }), 404),
        }
    }

    async fn handle_insert_if_absent(
        &self,
        store: &DoSqlStore,
        key: &str,
        body: &[u8],
        now_ms: i64,
    ) -> worker::Result<Response> {
        let payload: PutEntryRequest = match serde_json::from_slice(body) {
            Ok(parsed) => parsed,
            Err(err) => {
                return json_response(
                    &serde_json::json!({ "error": format!("invalid insert payload: {err}") }),
                    400,
                );
            }
        };
        // Remove an expired row with the same key before inserting.
        let _ = store
            .execute(
                "DELETE FROM auth_state_entries WHERE key = ? AND expires_at_ms > 0 AND expires_at_ms <= ?",
                &[DataValue::Text(key.to_string()), DataValue::Integer(now_ms)],
            )
            .await;
        let expires_at_ms = match payload.ttl_ms {
            Some(ttl) if ttl > 0 => now_ms.saturating_add(ttl),
            _ => 0,
        };
        match store
            .execute(
                "INSERT INTO auth_state_entries (key, value, expires_at_ms, updated_at_ms) \
                 VALUES (?, ?, ?, ?) ON CONFLICT(key) DO NOTHING",
                &[
                    DataValue::Text(key.to_string()),
                    DataValue::Text(payload.value),
                    DataValue::Integer(expires_at_ms),
                    DataValue::Integer(now_ms),
                ],
            )
            .await
        {
            Ok(changed) => json_response(&serde_json::json!({ "inserted": changed > 0 }), 200),
            Err(err) => json_response(&serde_json::json!({ "error": err.to_string() }), 500),
        }
    }
}

impl DurableObject for AuthStateDo {
    fn new(state: State, _env: Env) -> Self {
        console_error_panic_hook::set_once();
        Self {
            state,
            schema_ready: AtomicBool::new(false),
        }
    }

    #[instrument(skip_all)]
    async fn fetch(&self, mut req: Request) -> worker::Result<Response> {
        let method = req.method().to_string();
        let parsed_url = req.url()?;
        let path = parsed_url.path().to_string();

        if method == "GET" && path == "/health" {
            return json_response(
                &serde_json::json!({ "status": "ok", "engine": "do_sqlite" }),
                200,
            );
        }

        let ctx = match Ctx::try_host() {
            Ok(c) => c,
            Err(err) => {
                return json_response(
                    &serde_json::json!({ "error": format!("host context failed: {err}") }),
                    500,
                );
            }
        };
        let now_ms = now_millis(&ctx);

        let store = match self.open_store().await {
            Ok(s) => s,
            Err(err) => return json_response(&serde_json::json!({ "error": err }), 500),
        };

        if method == "GET" && path == "/kv" {
            let prefix = parsed_url
                .query_pairs()
                .find(|(k, _)| k == "prefix")
                .map(|(_, v)| v.into_owned());
            let (sql, params) = match prefix {
                Some(p) if !p.is_empty() => {
                    let escaped = p
                        .replace('\\', "\\\\")
                        .replace('%', "\\%")
                        .replace('_', "\\_");
                    (
                        "SELECT key FROM auth_state_entries \
                         WHERE key LIKE ? ESCAPE '\\' AND (expires_at_ms = 0 OR expires_at_ms > ?) \
                         ORDER BY key",
                        vec![
                            DataValue::Text(format!("{escaped}%")),
                            DataValue::Integer(now_ms),
                        ],
                    )
                }
                _ => (
                    "SELECT key FROM auth_state_entries \
                     WHERE expires_at_ms = 0 OR expires_at_ms > ? \
                     ORDER BY key",
                    vec![DataValue::Integer(now_ms)],
                ),
            };
            let mut stream = match store.query(sql, &params).await {
                Ok(s) => s,
                Err(err) => {
                    return json_response(&serde_json::json!({ "error": err.to_string() }), 500);
                }
            };
            let mut keys = Vec::new();
            while let Some(item) = stream.next().await {
                if let Ok(row) = item {
                    if let Ok(k) = row.get_by_name::<String>("key") {
                        keys.push(k);
                    }
                }
            }
            return json_response(&serde_json::json!({ "keys": keys }), 200);
        }

        let Some(rest) = path.strip_prefix("/kv/") else {
            return json_response(&serde_json::json!({ "error": "route not found" }), 404);
        };

        if let Some(encoded_key) = rest.strip_suffix("/take") {
            if method != "POST" {
                return json_response(&serde_json::json!({ "error": "method not allowed" }), 405);
            }
            let key = urlencoding::decode(encoded_key)
                .map_err(|err| worker::Error::RustError(err.to_string()))?;
            debug!(key_len = key.len(), "AuthStateDo atomic take");
            return self.handle_take(&store, &key, now_ms).await;
        }

        if let Some(encoded_key) = rest.strip_suffix("/exists") {
            if method != "GET" {
                return json_response(&serde_json::json!({ "error": "method not allowed" }), 405);
            }
            let key = urlencoding::decode(encoded_key)
                .map_err(|err| worker::Error::RustError(err.to_string()))?;
            let mut stream = match store
                .query(
                    "SELECT 1 FROM auth_state_entries \
                     WHERE key = ? AND (expires_at_ms = 0 OR expires_at_ms > ?) LIMIT 1",
                    &[DataValue::Text(key.into_owned()), DataValue::Integer(now_ms)],
                )
                .await
            {
                Ok(s) => s,
                Err(err) => {
                    return json_response(&serde_json::json!({ "error": err.to_string() }), 500);
                }
            };
            let exists = matches!(stream.next().await, Some(Ok(_)));
            return json_response(&serde_json::json!({ "exists": exists }), 200);
        }

        if let Some(encoded_key) = rest.strip_suffix("/insert-if-absent") {
            if method != "POST" {
                return json_response(&serde_json::json!({ "error": "method not allowed" }), 405);
            }
            let key = urlencoding::decode(encoded_key)
                .map_err(|err| worker::Error::RustError(err.to_string()))?;
            let body = req.bytes().await?;
            return self
                .handle_insert_if_absent(&store, &key, &body, now_ms)
                .await;
        }

        let key = urlencoding::decode(rest)
            .map_err(|err| worker::Error::RustError(err.to_string()))?;
        match method.as_str() {
            "PUT" => {
                let body = req.bytes().await?;
                self.handle_put(&store, &key, &body, now_ms).await
            }
            "GET" => self.handle_get(&store, &key, now_ms).await,
            "DELETE" => {
                if let Err(err) = store
                    .execute(
                        "DELETE FROM auth_state_entries WHERE key = ?",
                        &[DataValue::Text(key.into_owned())],
                    )
                    .await
                {
                    return json_response(&serde_json::json!({ "error": err.to_string() }), 500);
                }
                json_response(&serde_json::json!({ "deleted": true }), 200)
            }
            _ => json_response(&serde_json::json!({ "error": "method not allowed" }), 405),
        }
    }
}

// ===========================================================================
// Per-request Durable Object stub scope + KeyValueStore implementation
// ===========================================================================

thread_local! {
    static CURRENT_AUTH_STATE_STUB: RefCell<Option<Rc<worker::Stub>>> = const { RefCell::new(None) };
}

/// Guard that binds the active [`AuthStateDo`] stub for one Worker request.
pub struct AuthStateBindingGuard {
    previous: Option<Rc<worker::Stub>>,
}

impl AuthStateBindingGuard {
    /// Bind the [`AuthStateDo`] stub from `env` for the current request.
    pub fn enter(env: &Env) -> Result<Self, String> {
        let ns = env
            .durable_object(AUTH_STATE_BINDING)
            .map_err(|err| format!("AUTH_STATE Durable Object binding missing: {err}"))?;
        let stub = ns
            .id_from_name(AUTH_STATE_INSTANCE)
            .map_err(|err| format!("AUTH_STATE id_from_name failed: {err}"))?
            .get_stub()
            .map_err(|err| format!("AUTH_STATE get_stub failed: {err}"))?;
        let previous = CURRENT_AUTH_STATE_STUB.with(|slot| slot.replace(Some(Rc::new(stub))));
        Ok(Self { previous })
    }
}

impl Drop for AuthStateBindingGuard {
    fn drop(&mut self) {
        let previous = self.previous.take();
        CURRENT_AUTH_STATE_STUB.with(|slot| {
            *slot.borrow_mut() = previous;
        });
    }
}

async fn stub_rpc(
    method: Method,
    path: &str,
    body: Option<String>,
) -> StorageResult<(u16, String)> {
    let stub = CURRENT_AUTH_STATE_STUB.with(|slot| slot.borrow().clone());
    let Some(stub) = stub else {
        return Err(StorageError::Backend(
            "AuthStateDo binding is not active for this request".to_string(),
        ));
    };
    let headers = Headers::new();
    let mut init = RequestInit::new();
    init.with_method(method);
    if let Some(json_body) = body {
        headers
            .set("Content-Type", "application/json")
            .map_err(|err| StorageError::Backend(err.to_string()))?;
        init.with_body(Some(wasm_bindgen::JsValue::from_str(&json_body)));
    }
    init.with_headers(headers);
    let url = format!("https://auth-state{path}");
    let request = Request::new_with_init(&url, &init)
        .map_err(|err| StorageError::Backend(format!("AuthStateDo request build failed: {err}")))?;
    let mut response = stub
        .fetch_with_request(request)
        .await
        .map_err(|err| StorageError::Backend(format!("AuthStateDo fetch failed: {err}")))?;
    let status = response.status_code();
    let text = response
        .text()
        .await
        .map_err(|err| StorageError::Backend(format!("AuthStateDo body read failed: {err}")))?;
    Ok((status, text))
}

/// [`KeyValueStore`] client that persists ephemeral auth state in [`AuthStateDo`].
#[derive(Clone, Default)]
pub struct DoAuthStateKvStore;

impl DoAuthStateKvStore {
    /// Create a new [`AuthStateDo`]-backed key-value store handle.
    #[must_use]
    pub fn new() -> Self {
        Self
    }

    /// Store one JSON-serializable value with an explicit time to live (TTL) in milliseconds.
    pub async fn set_with_ttl<V: Serialize + Send + 'static>(
        &self,
        key: &str,
        value: &V,
        ttl_ms: i64,
    ) -> StorageResult<()> {
        let encoded = serde_json::to_string(value)
            .map_err(|err| StorageError::Serialization(err.to_string()))?;
        let key_enc = urlencoding::encode(key).into_owned();
        let body = serde_json::json!({ "value": encoded, "ttl_ms": ttl_ms }).to_string();
        SendWrapper::new(async move {
            let (status, text) =
                stub_rpc(Method::Put, &format!("/kv/{key_enc}"), Some(body)).await?;
            if status != 200 {
                warn!(status, "AuthStateDo set_with_ttl failed");
                return Err(StorageError::Backend(format!(
                    "AuthStateDo put returned HTTP {status}: {text}"
                )));
            }
            Ok(())
        })
        .await
    }
}

#[async_trait::async_trait]
impl KeyValueStore for DoAuthStateKvStore {
    async fn get<V: DeserializeOwned + Send + 'static>(
        &self,
        key: &str,
    ) -> StorageResult<Option<V>> {
        let key_enc = urlencoding::encode(key).into_owned();
        let raw_opt = SendWrapper::new(async move {
            let (status, text) = stub_rpc(Method::Get, &format!("/kv/{key_enc}"), None).await?;
            if status == 404 {
                return Ok(None);
            }
            if status != 200 {
                return Err(StorageError::Backend(format!(
                    "AuthStateDo get returned HTTP {status}: {text}"
                )));
            }
            let parsed: serde_json::Value = serde_json::from_str(&text)
                .map_err(|err| StorageError::Serialization(err.to_string()))?;
            let raw = parsed
                .get("value")
                .and_then(serde_json::Value::as_str)
                .ok_or_else(|| StorageError::Serialization("missing value field".to_string()))?;
            Ok(Some(raw.to_string()))
        })
        .await?;
        match raw_opt {
            Some(raw) => {
                let value: V = serde_json::from_str(&raw)
                    .map_err(|err| StorageError::Serialization(err.to_string()))?;
                Ok(Some(value))
            }
            None => Ok(None),
        }
    }

    async fn set<V: Serialize + Send + 'static>(&self, key: &str, value: V) -> StorageResult<()> {
        let encoded = serde_json::to_string(&value)
            .map_err(|err| StorageError::Serialization(err.to_string()))?;
        let key_enc = urlencoding::encode(key).into_owned();
        let body = serde_json::json!({ "value": encoded }).to_string();
        SendWrapper::new(async move {
            let (status, text) =
                stub_rpc(Method::Put, &format!("/kv/{key_enc}"), Some(body)).await?;
            if status != 200 {
                return Err(StorageError::Backend(format!(
                    "AuthStateDo set returned HTTP {status}: {text}"
                )));
            }
            Ok(())
        })
        .await
    }

    async fn delete(&self, key: &str) -> StorageResult<()> {
        let key_enc = urlencoding::encode(key).into_owned();
        SendWrapper::new(async move {
            let (status, text) = stub_rpc(Method::Delete, &format!("/kv/{key_enc}"), None).await?;
            if status != 200 {
                return Err(StorageError::Backend(format!(
                    "AuthStateDo delete returned HTTP {status}: {text}"
                )));
            }
            Ok(())
        })
        .await
    }

    fn take_is_atomic(&self) -> bool {
        true
    }

    async fn take<V: DeserializeOwned + Send + 'static>(
        &self,
        key: &str,
    ) -> StorageResult<Option<V>> {
        let key_enc = urlencoding::encode(key).into_owned();
        let raw_opt = SendWrapper::new(async move {
            let (status, text) =
                stub_rpc(Method::Post, &format!("/kv/{key_enc}/take"), None).await?;
            if status == 404 {
                return Ok(None);
            }
            if status != 200 {
                return Err(StorageError::Backend(format!(
                    "AuthStateDo take returned HTTP {status}: {text}"
                )));
            }
            let parsed: serde_json::Value = serde_json::from_str(&text)
                .map_err(|err| StorageError::Serialization(err.to_string()))?;
            let raw = parsed
                .get("value")
                .and_then(serde_json::Value::as_str)
                .ok_or_else(|| StorageError::Serialization("missing value field".to_string()))?;
            Ok(Some(raw.to_string()))
        })
        .await?;
        match raw_opt {
            Some(raw) => {
                let value: V = serde_json::from_str(&raw)
                    .map_err(|err| StorageError::Serialization(err.to_string()))?;
                Ok(Some(value))
            }
            None => Ok(None),
        }
    }

    async fn exists(&self, key: &str) -> StorageResult<bool> {
        let key_enc = urlencoding::encode(key).into_owned();
        SendWrapper::new(async move {
            let (status, text) =
                stub_rpc(Method::Get, &format!("/kv/{key_enc}/exists"), None).await?;
            if status != 200 {
                return Err(StorageError::Backend(format!(
                    "AuthStateDo exists returned HTTP {status}: {text}"
                )));
            }
            let parsed: serde_json::Value = serde_json::from_str(&text)
                .map_err(|err| StorageError::Serialization(err.to_string()))?;
            Ok(parsed
                .get("exists")
                .and_then(serde_json::Value::as_bool)
                .unwrap_or(false))
        })
        .await
    }

    async fn list_keys(&self, prefix: Option<&str>) -> StorageResult<AsyncListStream> {
        let path = match prefix {
            Some(p) if !p.is_empty() => format!("/kv?prefix={}", urlencoding::encode(p)),
            _ => "/kv".to_string(),
        };
        let keys: Vec<String> = SendWrapper::new(async move {
            let (status, text) = stub_rpc(Method::Get, &path, None).await?;
            if status != 200 {
                return Err(StorageError::Backend(format!(
                    "AuthStateDo list_keys returned HTTP {status}: {text}"
                )));
            }
            let parsed: serde_json::Value = serde_json::from_str(&text)
                .map_err(|err| StorageError::Serialization(err.to_string()))?;
            let items = parsed
                .get("keys")
                .and_then(serde_json::Value::as_array)
                .cloned()
                .unwrap_or_default()
                .into_iter()
                .filter_map(|v| v.as_str().map(ToOwned::to_owned))
                .collect();
            Ok(items)
        })
        .await?;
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
            .map_err(|err| StorageError::Serialization(err.to_string()))?;
        let key_enc = urlencoding::encode(key).into_owned();
        let body = serde_json::json!({ "value": encoded }).to_string();
        SendWrapper::new(async move {
            let (status, text) = stub_rpc(
                Method::Post,
                &format!("/kv/{key_enc}/insert-if-absent"),
                Some(body),
            )
            .await?;
            if status != 200 {
                return Err(StorageError::Backend(format!(
                    "AuthStateDo insert_if_absent returned HTTP {status}: {text}"
                )));
            }
            let parsed: serde_json::Value = serde_json::from_str(&text)
                .map_err(|err| StorageError::Serialization(err.to_string()))?;
            Ok(parsed
                .get("inserted")
                .and_then(serde_json::Value::as_bool)
                .unwrap_or(false))
        })
        .await
    }
}
