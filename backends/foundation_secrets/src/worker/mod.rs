//! Reusable Cloudflare Worker edge router and SQLite Durable Objects host for
//! `foundation_secrets`.
//!
//! This module provides three building blocks:
//!
//! - [`VaultRegistryDo`]: a singleton Durable Object backed by SQLite that
//!   registers named vaults and initializes each vault Durable Object.
//! - [`SecretsVaultDo`]: one isolated Durable Object per named vault, backed
//!   by its own SQLite database for secrets, scoped tokens, migrations, and
//!   append-only audit events.
//! - [`SecretsEdgeRouter`]: an edge Worker router that serves `/healthz` and
//!   routes `/internal/vaults*` traffic to [`VaultRegistryDo`] or the target
//!   [`SecretsVaultDo`].

use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use foundation_context::Ctx;
use foundation_db::{DoSqlStore, QueryStore as _, WorkerDoSql};
use serde::Deserialize;
use sha2::{Digest as _, Sha256};
use subtle::ConstantTimeEq as _;

use crate::access::{hash_token, SqlTokenPolicyStore, TokenPolicyConfig};
use crate::audit_stream::{AuditStreamConfig, SqlAuditStream};
use crate::sealing::{KekSealer, KeySealer};
use crate::service::{SecretsServiceHandler, ServiceResponse};
use crate::vault::{
    SecretValue, SecretVaultManager, SecretVaultStore as _, SqlSecretVaultStore, VaultName,
    CREATE_SECRETS_TABLES_SQL,
};

/// Default Cloudflare Durable Object binding name for [`VaultRegistryDo`].
pub const DEFAULT_VAULT_REGISTRY_BINDING: &str = "VAULT_REGISTRY";

/// Default Cloudflare Durable Object binding name for [`SecretsVaultDo`].
pub const DEFAULT_SECRETS_VAULT_BINDING: &str = "SECRETS_VAULT";

/// Default singleton instance name for [`VaultRegistryDo`].
pub const DEFAULT_REGISTRY_INSTANCE_NAME: &str = "registry";

#[derive(Deserialize)]
struct KekKeySpec {
    kek_id: String,
    kek_hex: String,
}

#[derive(Deserialize)]
struct VaultKekConfig {
    active: KekKeySpec,
    #[serde(default)]
    previous: Vec<KekKeySpec>,
}

#[derive(Deserialize)]
struct SyncActiveKekRequest {
    active_kek_id: String,
}

#[derive(Deserialize)]
struct BulkPutEntry {
    scope: String,
    name: String,
    value: String,
    #[serde(default)]
    tags: BTreeSet<String>,
}

#[derive(Deserialize)]
struct BulkPutRequest {
    #[serde(default)]
    scope: Option<String>,
    #[serde(default)]
    tags: BTreeSet<String>,
    #[serde(default)]
    secrets: BTreeMap<String, String>,
    #[serde(default)]
    entries: Vec<BulkPutEntry>,
}

type DoSecretsHandler = SecretsServiceHandler<
    SqlSecretVaultStore<DoSqlStore>,
    SqlAuditStream<DoSqlStore>,
    SqlTokenPolicyStore<DoSqlStore>,
>;

fn env_string(env: &worker::Env, name: &str) -> Option<String> {
    env.secret(name)
        .ok()
        .map(|value| value.to_string())
        .or_else(|| env.var(name).ok().map(|value| value.to_string()))
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

fn decode_hex_key_32(raw_hex: &str, label: &str) -> Result<[u8; 32], String> {
    let bytes = hex::decode(raw_hex.trim())
        .map_err(|err| format!("{label} is not valid hexadecimal: {err}"))?;
    bytes
        .try_into()
        .map_err(|_| format!("{label} must decode to exactly 32 bytes"))
}

fn derive_vault_default_key(vault_name: &VaultName, master_key: &[u8; 32]) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(b"foundation_secrets:vault_kek:v1:");
    hasher.update(vault_name.as_str().as_bytes());
    hasher.update(b":");
    hasher.update(master_key);
    let digest = hasher.finalize();
    let mut key = [0u8; 32];
    key.copy_from_slice(&digest);
    key
}

fn json_response(body: &serde_json::Value, status: u16) -> worker::Result<worker::Response> {
    let headers = worker::Headers::new();
    headers.set("Content-Type", "application/json")?;
    let serialized = serde_json::to_string(body).unwrap_or_else(|_| "{}".to_string());
    Ok(worker::Response::ok(serialized)?
        .with_status(status)
        .with_headers(headers))
}

fn extract_bearer(header: Option<&str>) -> Option<&str> {
    let raw = header?.trim();
    if raw.is_empty() {
        return None;
    }
    if let Some(stripped) = raw
        .strip_prefix("Bearer ")
        .or_else(|| raw.strip_prefix("bearer "))
    {
        let token = stripped.trim();
        return (!token.is_empty()).then_some(token);
    }
    Some(raw)
}

fn is_owner_bearer(env: &worker::Env, auth_header: Option<&str>) -> Result<bool, String> {
    let owner_raw = env_string(env, "VAULT_OWNER_TOKEN")
        .ok_or_else(|| "VAULT_OWNER_TOKEN binding is required".to_string())?;
    let Some(candidate) = extract_bearer(auth_header) else {
        return Ok(false);
    };
    let expected_hash = hash_token(&owner_raw);
    let candidate_hash = hash_token(candidate);
    Ok(bool::from(
        candidate_hash.as_bytes().ct_eq(expected_hash.as_bytes()),
    ))
}

async fn read_request_parts(
    req: &mut worker::Request,
) -> worker::Result<(String, String, String, Option<String>, Vec<u8>)> {
    let method = req.method().to_string();
    let parsed_url = req.url()?;
    let path = parsed_url.path().to_string();
    let path_and_query = match parsed_url.query() {
        Some(query) if !query.is_empty() => format!("{path}?{query}"),
        _ => path.clone(),
    };
    let auth_header = req.headers().get("Authorization")?;
    let body_bytes = if matches!(method.as_str(), "GET" | "HEAD") {
        Vec::new()
    } else {
        req.bytes().await?
    };
    Ok((method, path, path_and_query, auth_header, body_bytes))
}

fn parse_method(method: &str) -> worker::Method {
    match method {
        "HEAD" => worker::Method::Head,
        "POST" => worker::Method::Post,
        "PUT" => worker::Method::Put,
        "DELETE" => worker::Method::Delete,
        "PATCH" => worker::Method::Patch,
        "OPTIONS" => worker::Method::Options,
        _ => worker::Method::Get,
    }
}

async fn forward_to_stub(
    stub: &worker::Stub,
    method: &str,
    path_and_query: &str,
    auth_header: Option<&str>,
    body: &[u8],
) -> worker::Result<worker::Response> {
    let headers = worker::Headers::new();
    if let Some(auth) = auth_header {
        headers.set("Authorization", auth)?;
    }
    let mut init = worker::RequestInit::new();
    init.with_method(parse_method(method));
    if !body.is_empty() {
        headers.set("Content-Type", "application/json")?;
        let text = String::from_utf8_lossy(body).into_owned();
        init.with_body(Some(wasm_bindgen::JsValue::from_str(&text)));
    }
    init.with_headers(headers);
    let target_url = format!("https://internal{path_and_query}");
    let request = worker::Request::new_with_init(&target_url, &init)?;
    stub.fetch_with_request(request).await
}

async fn open_do_storage(
    state: &worker::State,
    schema_ready: &AtomicBool,
) -> Result<Arc<DoSqlStore>, String> {
    let sql = Arc::new(WorkerDoSql::new(state.storage().sql()));
    let storage = Arc::new(DoSqlStore::new(sql, "secrets"));
    if !schema_ready.load(Ordering::Acquire) {
        storage
            .execute_batch(CREATE_SECRETS_TABLES_SQL)
            .await
            .map_err(|err| format!("Durable Object SQLite schema setup failed: {err}"))?;
        schema_ready.store(true, Ordering::Release);
    }
    Ok(storage)
}

fn build_do_handler(
    storage: &Arc<DoSqlStore>,
    env: &worker::Env,
    target_vault: Option<&VaultName>,
) -> Result<(DoSecretsHandler, Arc<SqlSecretVaultStore<DoSqlStore>>, Ctx), String> {
    let ctx =
        Ctx::try_host().map_err(|err| format!("host context initialization failed: {err}"))?;
    let env_bundle = (*ctx
        .require_env()
        .map_err(|err| format!("host effect bundle missing: {err}"))?)
    .clone();

    let owner_token_raw = env_string(env, "VAULT_OWNER_TOKEN")
        .ok_or_else(|| "VAULT_OWNER_TOKEN binding is required".to_string())?;

    let vault_store = Arc::new(SqlSecretVaultStore::new(Arc::clone(storage)));
    let audit_stream = Arc::new(SqlAuditStream::new(
        Arc::clone(storage),
        AuditStreamConfig::default(),
    ));
    let token_policy = Arc::new(SqlTokenPolicyStore::new(Arc::clone(storage)));
    let manager = SecretVaultManager::new(Arc::clone(&vault_store), audit_stream, ctx.clone());

    let mut registered_vaults = BTreeSet::new();
    if let Some(vault_keks_raw) = env_string(env, "VAULT_KEKS_JSON") {
        let vault_keks: BTreeMap<String, VaultKekConfig> = serde_json::from_str(&vault_keks_raw)
            .map_err(|err| format!("VAULT_KEKS_JSON is not valid JSON: {err}"))?;
        for (vault_raw, spec) in vault_keks {
            let vault_name = VaultName::new(&vault_raw)
                .map_err(|err| format!("invalid vault name in VAULT_KEKS_JSON: {err}"))?;
            let active_bytes = decode_hex_key_32(
                &spec.active.kek_hex,
                &format!("VAULT_KEKS_JSON[{vault_raw}].active.kek_hex"),
            )?;
            let active_sealer: Arc<dyn KeySealer> = Arc::new(KekSealer::new(
                spec.active.kek_id,
                active_bytes,
                env_bundle.clone(),
            ));
            let mut previous_sealers: Vec<Arc<dyn KeySealer>> =
                Vec::with_capacity(spec.previous.len());
            for (idx, prev) in spec.previous.into_iter().enumerate() {
                let prev_bytes = decode_hex_key_32(
                    &prev.kek_hex,
                    &format!("VAULT_KEKS_JSON[{vault_raw}].previous[{idx}].kek_hex"),
                )?;
                previous_sealers.push(Arc::new(KekSealer::new(
                    prev.kek_id,
                    prev_bytes,
                    env_bundle.clone(),
                )));
            }
            registered_vaults.insert(vault_name.clone());
            manager
                .register_vault_sealer(vault_name, active_sealer, previous_sealers)
                .map_err(|err| format!("failed to register sealer for {vault_raw}: {err}"))?;
        }
    }

    if let Some(vault_name) = target_vault {
        if !registered_vaults.contains(vault_name) {
            if let Some(default_hex) = env_string(env, "VAULT_DEFAULT_KEK_HEX") {
                let master = decode_hex_key_32(&default_hex, "VAULT_DEFAULT_KEK_HEX")?;
                let derived = derive_vault_default_key(vault_name, &master);
                let kek_id = env_string(env, "VAULT_DEFAULT_KEK_ID")
                    .unwrap_or_else(|| "kek-default-v1".to_string());
                let sealer: Arc<dyn KeySealer> =
                    Arc::new(KekSealer::new(kek_id, derived, env_bundle));
                manager
                    .register_vault_sealer(vault_name.clone(), sealer, Vec::new())
                    .map_err(|err| {
                        format!(
                            "failed to register derived sealer for {}: {err}",
                            vault_name.as_str()
                        )
                    })?;
            }
        }
    }

    let owner_token = SecretValue::new(owner_token_raw);
    let handler = SecretsServiceHandler::new(
        Arc::new(manager),
        token_policy,
        &owner_token,
        TokenPolicyConfig::default(),
        AuditStreamConfig::default(),
    );
    Ok((handler, vault_store, ctx))
}

/// Reusable singleton Durable Object that manages the SQLite vault registry.
///
/// Each `POST /internal/vaults` request records the named vault in the
/// registry database and initializes the target [`SecretsVaultDo`] instance.
pub struct VaultRegistryDo {
    state: worker::State,
    env: worker::Env,
    secrets_vault_binding: String,
    schema_ready: AtomicBool,
}

impl std::fmt::Debug for VaultRegistryDo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("VaultRegistryDo")
            .field("secrets_vault_binding", &self.secrets_vault_binding)
            .finish_non_exhaustive()
    }
}

impl VaultRegistryDo {
    /// Create a vault registry Durable Object handler with the default
    /// `SECRETS_VAULT` binding name.
    #[must_use]
    pub fn new(state: worker::State, env: worker::Env) -> Self {
        Self {
            state,
            env,
            secrets_vault_binding: DEFAULT_SECRETS_VAULT_BINDING.to_string(),
            schema_ready: AtomicBool::new(false),
        }
    }

    /// Override the Durable Object namespace binding name for vault instances.
    #[must_use]
    pub fn with_secrets_vault_binding(mut self, binding: impl Into<String>) -> Self {
        self.secrets_vault_binding = binding.into();
        self
    }

    /// Handle one Durable Object HTTP request against the vault registry.
    ///
    /// # Errors
    /// Returns a [`worker::Error`] when request reading, header setup, or
    /// Durable Object forwarding fails.
    #[allow(clippy::too_many_lines)]
    pub async fn fetch(&self, mut req: worker::Request) -> worker::Result<worker::Response> {
        let (method, path, path_and_query, auth_header, body_bytes) =
            read_request_parts(&mut req).await?;

        let storage = match open_do_storage(&self.state, &self.schema_ready).await {
            Ok(store) => store,
            Err(err) => return json_response(&serde_json::json!({ "error": err }), 500),
        };

        let segments: Vec<&str> = path
            .trim_matches('/')
            .split('/')
            .filter(|segment| !segment.is_empty())
            .collect();

        // Internal router probe to confirm vault registration before routing.
        if let ("GET", ["internal", "registry", "exists", vault_raw]) =
            (method.as_str(), segments.as_slice())
        {
            match is_owner_bearer(&self.env, auth_header.as_deref()) {
                Ok(true) => {}
                Ok(false) => {
                    return json_response(
                        &serde_json::json!({ "error": "unauthorized: owner token required" }),
                        401,
                    );
                }
                Err(err) => return json_response(&serde_json::json!({ "error": err }), 500),
            }
            let vault_name = match VaultName::new(vault_raw) {
                Ok(name) => name,
                Err(err) => {
                    let resp = ServiceResponse::from_error(&err);
                    return json_response(&resp.body, resp.status);
                }
            };
            let vault_store = SqlSecretVaultStore::new(storage);
            return match vault_store.get_vault(&vault_name).await {
                Ok(Some(record)) => {
                    json_response(&serde_json::json!({ "exists": true, "vault": record }), 200)
                }
                Ok(None) => json_response(
                    &serde_json::json!({
                        "exists": false,
                        "error": format!("vault not found: {}", vault_name.as_str()),
                    }),
                    404,
                ),
                Err(err) => {
                    let resp = ServiceResponse::from_error(&err);
                    json_response(&resp.body, resp.status)
                }
            };
        }

        // Internal sync from `SecretsVaultDo` after KEK rotation completes.
        if let ("POST", ["internal", "registry", "vaults", vault_raw, "active-kek"]) =
            (method.as_str(), segments.as_slice())
        {
            match is_owner_bearer(&self.env, auth_header.as_deref()) {
                Ok(true) => {}
                Ok(false) => {
                    return json_response(
                        &serde_json::json!({ "error": "unauthorized: owner token required" }),
                        401,
                    );
                }
                Err(err) => return json_response(&serde_json::json!({ "error": err }), 500),
            }
            let vault_name = match VaultName::new(vault_raw) {
                Ok(name) => name,
                Err(err) => {
                    let resp = ServiceResponse::from_error(&err);
                    return json_response(&resp.body, resp.status);
                }
            };
            let payload: SyncActiveKekRequest = match serde_json::from_slice(&body_bytes) {
                Ok(req_body) => req_body,
                Err(err) => {
                    return json_response(
                        &serde_json::json!({ "error": format!("invalid active-kek payload: {err}") }),
                        400,
                    );
                }
            };
            let vault_store = SqlSecretVaultStore::new(storage);
            return match vault_store
                .update_vault_active_kek(&vault_name, payload.active_kek_id.trim())
                .await
            {
                Ok(()) => json_response(&serde_json::json!({ "updated": true }), 200),
                Err(err) => {
                    let resp = ServiceResponse::from_error(&err);
                    json_response(&resp.body, resp.status)
                }
            };
        }

        match (method.as_str(), segments.as_slice()) {
            ("POST" | "GET", ["internal", "vaults"]) => {}
            _ => return json_response(&serde_json::json!({ "error": "route not found" }), 404),
        }

        let (handler, _, ctx) = match build_do_handler(&storage, &self.env, None) {
            Ok(parts) => parts,
            Err(err) => return json_response(&serde_json::json!({ "error": err }), 500),
        };

        let response = handler
            .dispatch(
                &method,
                &path_and_query,
                auth_header.as_deref(),
                &body_bytes,
                &ctx,
            )
            .await;

        if method == "POST" && response.status == 201 {
            if let Some(created_name) = response
                .body
                .get("vault")
                .and_then(|vault| vault.get("name"))
                .and_then(serde_json::Value::as_str)
            {
                let namespace = self.env.durable_object(&self.secrets_vault_binding)?;
                let stub = namespace.id_from_name(created_name)?.get_stub()?;
                let mut init_res = forward_to_stub(
                    &stub,
                    "POST",
                    "/internal/vaults",
                    auth_header.as_deref(),
                    &body_bytes,
                )
                .await?;
                let init_status = init_res.status_code();
                if init_status != 201 && init_status != 409 {
                    let init_text = init_res.text().await.unwrap_or_default();
                    return json_response(
                        &serde_json::json!({
                            "error": format!("vault Durable Object initialization failed ({init_status}): {init_text}"),
                        }),
                        500,
                    );
                }
            }
        }

        json_response(&response.body, response.status)
    }
}

/// Reusable per-vault Durable Object backed by its own isolated SQLite store.
///
/// Each named vault runs inside its own Durable Object instance keyed by
/// `vault_name`, keeping secrets, tokens, migrations, and audit events
/// physically isolated per vault.
pub struct SecretsVaultDo {
    state: worker::State,
    env: worker::Env,
    registry_binding: String,
    registry_instance: String,
    schema_ready: AtomicBool,
}

impl std::fmt::Debug for SecretsVaultDo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SecretsVaultDo")
            .field("registry_binding", &self.registry_binding)
            .field("registry_instance", &self.registry_instance)
            .finish_non_exhaustive()
    }
}

impl SecretsVaultDo {
    /// Create a per-vault Durable Object handler with default registry bindings.
    #[must_use]
    pub fn new(state: worker::State, env: worker::Env) -> Self {
        Self {
            state,
            env,
            registry_binding: DEFAULT_VAULT_REGISTRY_BINDING.to_string(),
            registry_instance: DEFAULT_REGISTRY_INSTANCE_NAME.to_string(),
            schema_ready: AtomicBool::new(false),
        }
    }

    /// Override the Durable Object binding name used to notify [`VaultRegistryDo`].
    #[must_use]
    pub fn with_registry_binding(mut self, binding: impl Into<String>) -> Self {
        self.registry_binding = binding.into();
        self
    }

    async fn sync_registry_active_kek(&self, vault_name: &str, active_kek_id: &str) {
        let Ok(namespace) = self.env.durable_object(&self.registry_binding) else {
            return;
        };
        let Ok(id) = namespace.id_from_name(&self.registry_instance) else {
            return;
        };
        let Ok(stub) = id.get_stub() else {
            return;
        };
        let Some(owner_token) = env_string(&self.env, "VAULT_OWNER_TOKEN") else {
            return;
        };
        let auth = format!("Bearer {owner_token}");
        let body = serde_json::json!({ "active_kek_id": active_kek_id }).to_string();
        let path = format!("/internal/registry/vaults/{vault_name}/active-kek");
        let _ = forward_to_stub(&stub, "POST", &path, Some(&auth), body.as_bytes()).await;
    }

    /// Handle one Durable Object HTTP request against this isolated vault.
    ///
    /// # Errors
    /// Returns a [`worker::Error`] when request reading or response creation fails.
    pub async fn fetch(&self, mut req: worker::Request) -> worker::Result<worker::Response> {
        let (method, path, path_and_query, auth_header, body_bytes) =
            read_request_parts(&mut req).await?;

        if !path.starts_with("/internal/") {
            return json_response(&serde_json::json!({ "error": "route not found" }), 404);
        }
        if extract_bearer(auth_header.as_deref()).is_none() {
            return json_response(
                &serde_json::json!({ "error": "unauthorized: missing bearer token" }),
                401,
            );
        }

        let storage = match open_do_storage(&self.state, &self.schema_ready).await {
            Ok(store) => store,
            Err(err) => return json_response(&serde_json::json!({ "error": err }), 500),
        };

        let segments: Vec<&str> = path
            .trim_matches('/')
            .split('/')
            .filter(|segment| !segment.is_empty())
            .collect();

        let target_vault = match segments.as_slice() {
            ["internal", "vaults", vault_raw, ..] => VaultName::new(vault_raw).ok(),
            _ => None,
        };

        let (handler, _, ctx) = match build_do_handler(&storage, &self.env, target_vault.as_ref()) {
            Ok(parts) => parts,
            Err(err) => return json_response(&serde_json::json!({ "error": err }), 500),
        };

        // Handle bulk secret upload (`POST /internal/vaults/:vault/secrets/bulk`).
        if let ("POST", ["internal", "vaults", vault_raw, "secrets", "bulk"]) =
            (method.as_str(), segments.as_slice())
        {
            return self
                .handle_bulk_put(
                    &handler,
                    vault_raw,
                    auth_header.as_deref(),
                    &body_bytes,
                    &ctx,
                )
                .await;
        }

        // Alias `POST /internal/vaults/:vault/secrets/pull` to manifest resolve.
        let effective_path_and_query =
            if let ("POST", ["internal", "vaults", vault_raw, "secrets", "pull"]) =
                (method.as_str(), segments.as_slice())
            {
                format!("/internal/vaults/{vault_raw}/secrets/resolve")
            } else {
                path_and_query
            };

        let response = handler
            .dispatch(
                &method,
                &effective_path_and_query,
                auth_header.as_deref(),
                &body_bytes,
                &ctx,
            )
            .await;

        // Keep `VaultRegistryDo` active KEK metadata aligned after completed rotation.
        if let ("POST", ["internal", "vaults", vault_raw, "migrate"]) =
            (method.as_str(), segments.as_slice())
        {
            if response.status == 200 {
                let status = response
                    .body
                    .get("migration")
                    .and_then(|mig| mig.get("status"))
                    .and_then(serde_json::Value::as_str);
                let to_kek_id = response
                    .body
                    .get("migration")
                    .and_then(|mig| mig.get("to_kek_id"))
                    .and_then(serde_json::Value::as_str);
                if status == Some("completed") {
                    if let Some(new_kek_id) = to_kek_id {
                        self.sync_registry_active_kek(vault_raw, new_kek_id).await;
                    }
                }
            }
        }

        json_response(&response.body, response.status)
    }

    async fn handle_bulk_put(
        &self,
        handler: &DoSecretsHandler,
        vault_raw: &str,
        auth_header: Option<&str>,
        body_bytes: &[u8],
        ctx: &Ctx,
    ) -> worker::Result<worker::Response> {
        let vault_name = match VaultName::new(vault_raw) {
            Ok(name) => name,
            Err(err) => {
                let resp = ServiceResponse::from_error(&err);
                return json_response(&resp.body, resp.status);
            }
        };
        let payload: BulkPutRequest = match serde_json::from_slice(body_bytes) {
            Ok(parsed) => parsed,
            Err(err) => {
                return json_response(
                    &serde_json::json!({ "error": format!("invalid bulk put payload: {err}") }),
                    400,
                );
            }
        };

        let default_scope = payload
            .scope
            .as_deref()
            .map(str::trim)
            .filter(|scope| !scope.is_empty())
            .unwrap_or("env");

        let mut items: Vec<(String, String, String, BTreeSet<String>)> = Vec::new();
        for (name, value) in payload.secrets {
            items.push((default_scope.to_string(), name, value, payload.tags.clone()));
        }
        for entry in payload.entries {
            let mut combined_tags = payload.tags.clone();
            combined_tags.extend(entry.tags);
            items.push((entry.scope, entry.name, entry.value, combined_tags));
        }
        if items.is_empty() {
            return json_response(
                &serde_json::json!({ "error": "bulk put payload must include at least one secret" }),
                400,
            );
        }

        let mut stored = Vec::with_capacity(items.len());
        for (scope, name, value, tags) in items {
            let put_path = format!("/internal/vaults/{vault_name}/secrets/{scope}/{name}");
            let put_body = serde_json::json!({
                "value": value,
                "tags": tags,
            })
            .to_string();
            let put_res = handler
                .dispatch("PUT", &put_path, auth_header, put_body.as_bytes(), ctx)
                .await;
            if put_res.status != 200 {
                return json_response(&put_res.body, put_res.status);
            }
            if let Some(meta) = put_res.body.get("meta") {
                stored.push(meta.clone());
            }
        }

        json_response(
            &serde_json::json!({
                "vault": vault_name.as_str(),
                "count": stored.len(),
                "stored": stored,
            }),
            200,
        )
    }
}

/// Reusable Cloudflare Worker edge router for [`VaultRegistryDo`] and
/// [`SecretsVaultDo`].
#[derive(Debug, Clone)]
pub struct SecretsEdgeRouter {
    registry_binding: String,
    secrets_vault_binding: String,
    registry_instance: String,
}

impl Default for SecretsEdgeRouter {
    fn default() -> Self {
        Self::new()
    }
}

impl SecretsEdgeRouter {
    /// Create a router using the standard `VAULT_REGISTRY` and `SECRETS_VAULT`
    /// Durable Object binding names.
    #[must_use]
    pub fn new() -> Self {
        Self {
            registry_binding: DEFAULT_VAULT_REGISTRY_BINDING.to_string(),
            secrets_vault_binding: DEFAULT_SECRETS_VAULT_BINDING.to_string(),
            registry_instance: DEFAULT_REGISTRY_INSTANCE_NAME.to_string(),
        }
    }

    /// Override the Durable Object namespace binding name for [`VaultRegistryDo`].
    #[must_use]
    pub fn with_registry_binding(mut self, binding: impl Into<String>) -> Self {
        self.registry_binding = binding.into();
        self
    }

    /// Override the Durable Object namespace binding name for [`SecretsVaultDo`].
    #[must_use]
    pub fn with_secrets_vault_binding(mut self, binding: impl Into<String>) -> Self {
        self.secrets_vault_binding = binding.into();
        self
    }

    /// Route one incoming Worker HTTP request to `/healthz`,
    /// [`VaultRegistryDo`], or the target [`SecretsVaultDo`].
    ///
    /// # Errors
    /// Returns a [`worker::Error`] when Durable Object bindings fail.
    pub async fn fetch(
        &self,
        env: &worker::Env,
        mut req: worker::Request,
    ) -> worker::Result<worker::Response> {
        let (method, path, path_and_query, auth_header, body_bytes) =
            read_request_parts(&mut req).await?;

        if method == "GET" && path == "/healthz" {
            return json_response(
                &serde_json::json!({
                    "status": "ok",
                    "mode": "durable_object_sqlite",
                }),
                200,
            );
        }

        if !path.starts_with("/internal/") {
            return json_response(&serde_json::json!({ "error": "route not found" }), 404);
        }

        if extract_bearer(auth_header.as_deref()).is_none() {
            return json_response(
                &serde_json::json!({ "error": "unauthorized: missing bearer token" }),
                401,
            );
        }

        let segments: Vec<&str> = path
            .trim_matches('/')
            .split('/')
            .filter(|segment| !segment.is_empty())
            .collect();

        match (method.as_str(), segments.as_slice()) {
            ("POST" | "GET", ["internal", "vaults"]) => {
                let registry_ns = env.durable_object(&self.registry_binding)?;
                let stub = registry_ns
                    .id_from_name(&self.registry_instance)?
                    .get_stub()?;
                forward_to_stub(
                    &stub,
                    &method,
                    &path_and_query,
                    auth_header.as_deref(),
                    &body_bytes,
                )
                .await
            }
            (_, ["internal", "vaults", vault_raw, tail @ ..]) if !tail.is_empty() => {
                let vault_name = match VaultName::new(vault_raw) {
                    Ok(name) => name,
                    Err(err) => {
                        let error_response = ServiceResponse::from_error(&err);
                        return json_response(&error_response.body, error_response.status);
                    }
                };
                let Some(owner_token) = env_string(env, "VAULT_OWNER_TOKEN") else {
                    return json_response(
                        &serde_json::json!({ "error": "VAULT_OWNER_TOKEN binding is required" }),
                        500,
                    );
                };
                let registry_ns = env.durable_object(&self.registry_binding)?;
                let registry_stub = registry_ns
                    .id_from_name(&self.registry_instance)?
                    .get_stub()?;
                let owner_auth = format!("Bearer {owner_token}");
                let exists_path = format!("/internal/registry/exists/{vault_name}");
                let exists_res =
                    forward_to_stub(&registry_stub, "GET", &exists_path, Some(&owner_auth), &[])
                        .await?;
                if exists_res.status_code() != 200 {
                    let is_owner = is_owner_bearer(env, auth_header.as_deref()).unwrap_or(false);
                    if is_owner {
                        return json_response(
                            &serde_json::json!({
                                "error": format!("vault not found: {}", vault_name.as_str()),
                            }),
                            404,
                        );
                    }
                    return json_response(
                        &serde_json::json!({ "error": "unauthorized: invalid vault or token" }),
                        401,
                    );
                }

                let vault_ns = env.durable_object(&self.secrets_vault_binding)?;
                let vault_stub = vault_ns.id_from_name(vault_name.as_str())?.get_stub()?;
                forward_to_stub(
                    &vault_stub,
                    &method,
                    &path_and_query,
                    auth_header.as_deref(),
                    &body_bytes,
                )
                .await
            }
            _ => json_response(&serde_json::json!({ "error": "route not found" }), 404),
        }
    }
}
