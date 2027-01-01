#![allow(clippy::missing_errors_doc)]
#![allow(clippy::missing_panics_doc)]

//! Private multi-vault Cloudflare Worker accessed only over Service Bindings.
//!
//! This Worker initializes the Cloudflare D1 metadata schema with
//! `foundation_secrets::CREATE_SECRETS_TABLES_SQL` and dispatches every
//! `/internal/vaults*` request through `SecretsServiceHandler`. Each named
//! vault uses its own Key Encryption Key (KEK) configuration from
//! `VAULT_KEKS_JSON` and its own isolated Structured Query Language (SQL)
//! table (`secret_vault_<safe_name>`). Any path outside `/internal/` fails
//! closed with status 404.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use foundation_context::Ctx;
use foundation_db::{D1Database, D1WasmStorage, QueryStore as _};
use foundation_secrets::{
    AuditStreamConfig, KekSealer, KeySealer, SecretValue, SecretVaultManager,
    SecretsServiceHandler, SqlAuditStream, SqlSecretVaultStore, SqlTokenPolicyStore,
    TokenPolicyConfig, VaultName, CREATE_SECRETS_TABLES_SQL,
};
use serde::Deserialize;
use url::Url;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;

static SCHEMA_READY: AtomicBool = AtomicBool::new(false);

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

fn env_string(env: &worker::Env, name: &str) -> Option<String> {
    env.secret(name)
        .ok()
        .map(|val| val.to_string())
        .or_else(|| env.var(name).ok().map(|val| val.to_string()))
        .map(|val| val.trim().to_string())
        .filter(|val| !val.is_empty())
}

fn decode_hex_key_32(raw_hex: &str, label: &str) -> Result<[u8; 32], String> {
    let bytes = hex::decode(raw_hex.trim())
        .map_err(|err| format!("{label} is not valid hexadecimal: {err}"))?;
    bytes
        .try_into()
        .map_err(|_| format!("{label} must decode to exactly 32 bytes"))
}

fn json_response(body: &serde_json::Value, status: u16) -> web_sys::Response {
    let init = web_sys::ResponseInit::new();
    init.set_status(status);
    let headers = web_sys::Headers::new().expect("create response headers");
    headers
        .set("Content-Type", "application/json")
        .expect("set content-type header");
    init.set_headers(&headers);
    let serialized = serde_json::to_string(body).unwrap_or_else(|_| "{}".to_string());
    web_sys::Response::new_with_opt_str_and_init(Some(&serialized), &init)
        .expect("construct json response")
}

async fn read_body_bytes(req: &web_sys::Request, method: &str) -> Vec<u8> {
    if method == "GET" || method == "HEAD" {
        return Vec::new();
    }
    let Ok(promise) = req.text() else {
        return Vec::new();
    };
    match JsFuture::from(promise).await {
        Ok(val) => val.as_string().unwrap_or_default().into_bytes(),
        Err(_) => Vec::new(),
    }
}

async fn build_handler(
    env: &worker::Env,
) -> Result<
    (
        SecretsServiceHandler<
            SqlSecretVaultStore<D1WasmStorage>,
            SqlAuditStream<D1WasmStorage>,
            SqlTokenPolicyStore<D1WasmStorage>,
        >,
        Ctx,
    ),
    String,
> {
    let d1_db = env
        .d1("DB")
        .map_err(|err| format!("D1 binding error: {err:?}"))?;
    let db = Arc::new(D1Database::from(d1_db));
    let storage = Arc::new(D1WasmStorage::new(db, "secrets"));

    if !SCHEMA_READY.load(Ordering::Acquire) {
        storage
            .execute_batch(CREATE_SECRETS_TABLES_SQL)
            .await
            .map_err(|err| format!("D1 schema initialization failed: {err}"))?;
        SCHEMA_READY.store(true, Ordering::Release);
    }

    let ctx =
        Ctx::try_host().map_err(|err| format!("host context initialization failed: {err}"))?;
    let env_bundle = (*ctx
        .require_env()
        .map_err(|err| format!("host effect bundle missing: {err}"))?)
    .clone();

    let owner_token_raw = env_string(env, "VAULT_OWNER_TOKEN")
        .ok_or_else(|| "VAULT_OWNER_TOKEN binding is required".to_string())?;
    let vault_keks_raw = env_string(env, "VAULT_KEKS_JSON")
        .ok_or_else(|| "VAULT_KEKS_JSON binding is required".to_string())?;
    let vault_keks: BTreeMap<String, VaultKekConfig> = serde_json::from_str(&vault_keks_raw)
        .map_err(|err| format!("VAULT_KEKS_JSON is not valid JSON: {err}"))?;

    let vault_store = Arc::new(SqlSecretVaultStore::new(Arc::clone(&storage)));
    let audit_stream = Arc::new(SqlAuditStream::new(
        Arc::clone(&storage),
        AuditStreamConfig::default(),
    ));
    let token_policy = Arc::new(SqlTokenPolicyStore::new(storage));

    let manager = SecretVaultManager::new(vault_store, audit_stream, ctx.clone());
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
        let mut previous_sealers: Vec<Arc<dyn KeySealer>> = Vec::with_capacity(spec.previous.len());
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
        manager
            .register_vault_sealer(vault_name, active_sealer, previous_sealers)
            .map_err(|err| format!("failed to register sealer for {vault_raw}: {err}"))?;
    }

    let owner_token = SecretValue::new(owner_token_raw);
    let handler = SecretsServiceHandler::new(
        Arc::new(manager),
        token_policy,
        &owner_token,
        TokenPolicyConfig::default(),
        AuditStreamConfig::default(),
    );

    Ok((handler, ctx))
}

/// Handle one internal Cloudflare Worker Service-Binding request.
#[wasm_bindgen]
pub async fn fetch(req: web_sys::Request, env: worker::Env) -> web_sys::Response {
    console_error_panic_hook::set_once();

    let req_url = match Url::parse(&req.url()) {
        Ok(parsed) => parsed,
        Err(err) => {
            return json_response(
                &serde_json::json!({ "error": format!("invalid request URL: {err}") }),
                400,
            );
        }
    };

    let path = req_url.path();
    if !path.starts_with("/internal/") {
        return json_response(&serde_json::json!({ "error": "route not found" }), 404);
    }

    let path_and_query = match req_url.query() {
        Some(query) if !query.is_empty() => format!("{path}?{query}"),
        _ => path.to_string(),
    };

    let method = req.method();
    let auth_header = req.headers().get("Authorization").ok().flatten();
    let body_bytes = read_body_bytes(&req, &method).await;

    let (handler, ctx) = match build_handler(&env).await {
        Ok(parts) => parts,
        Err(err) => {
            return json_response(&serde_json::json!({ "error": err }), 500);
        }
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

    json_response(&response.body, response.status)
}
