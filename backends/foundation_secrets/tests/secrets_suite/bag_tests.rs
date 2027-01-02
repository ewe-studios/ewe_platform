//! Tests for [`SecretBag`]: redacted debug output, fail-closed validation,
//! three-tier resolution precedence, clock-driven refresh, and service
//! integration.

#![cfg(not(target_arch = "wasm32"))]

use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use foundation_secrets::{
    mint_token, AuditStreamConfig, MemoryAuditStream, MemorySecretVaultStore,
    MemoryTokenPolicyStore, ScopeAccess, SecretBag, SecretBagConfig, SecretBagError,
    SecretBagSource, SecretBagTransport, SecretManifest, SecretName, SecretResolveHttpRequest,
    SecretResolveHttpResponse, SecretScope, SecretValue, SecretVaultManager, SecretsServiceHandler,
    TokenPolicyConfig, TokenPolicyStore as _, VaultName,
};
use serde_json::json;
use zeroize::Zeroizing;

use crate::common::{test_ctx, test_sealer};

const BAG_MANIFEST_TOML: &str = r#"
[prod]
vault = "acme-prod"
DATABASE_URL = "db/url"
JWT_SIGNING_KEY = "auth/jwt_signing_key"
"#;

struct ScriptedTransport {
    calls: AtomicUsize,
    requests: Mutex<Vec<SecretResolveHttpRequest>>,
    responses: Mutex<Vec<Result<SecretResolveHttpResponse, SecretBagError>>>,
}

impl ScriptedTransport {
    fn with_responses(responses: Vec<Result<SecretResolveHttpResponse, SecretBagError>>) -> Self {
        Self {
            calls: AtomicUsize::new(0),
            requests: Mutex::new(Vec::new()),
            responses: Mutex::new(responses),
        }
    }

    fn call_count(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }

    fn recorded_requests(&self) -> Vec<SecretResolveHttpRequest> {
        self.requests.lock().expect("lock requests").clone()
    }
}

#[async_trait::async_trait]
impl SecretBagTransport for ScriptedTransport {
    async fn resolve(
        &self,
        request: SecretResolveHttpRequest,
    ) -> Result<SecretResolveHttpResponse, SecretBagError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        self.requests.lock().expect("lock requests").push(request);
        let mut queue = self.responses.lock().expect("lock responses");
        if queue.is_empty() {
            return Err(SecretBagError::Transport(
                "no scripted response remaining".to_string(),
            ));
        }
        queue.remove(0)
    }
}

fn ok_resolve_response(entries: &[(&str, &str)]) -> SecretResolveHttpResponse {
    let mut map = serde_json::Map::new();
    for (key, value) in entries {
        map.insert(
            (*key).to_string(),
            serde_json::Value::String((*value).to_string()),
        );
    }
    SecretResolveHttpResponse {
        status: 200,
        body: Zeroizing::new(json!({ "env": map }).to_string()),
    }
}

fn manifest() -> SecretManifest {
    SecretManifest::parse_toml(BAG_MANIFEST_TOML).expect("parse bag manifest")
}

#[test]
fn bag_debug_never_leaks_secret_values() {
    let (ctx, _clock) = test_ctx(1);
    let config = SecretBagConfig::default()
        .with_vault_url("https://vault.example.test")
        .with_vault_token("tok-super-secret-bearer-999")
        .with_cf_access_credentials("cf-id-public", "cf-secret-private-888");
    let transport = ScriptedTransport::with_responses(vec![Ok(ok_resolve_response(&[
        (
            "DATABASE_URL",
            "postgres://user:top-secret-pass@db.internal/app",
        ),
        ("JWT_SIGNING_KEY", "jwt-ultra-secret-signing-material"),
    ]))]);
    let env_lookup = |_key: &str| None;

    let bag = futures_lite::future::block_on(SecretBag::load_with_providers(
        &manifest(),
        "prod",
        config.clone(),
        &ctx,
        Some(&transport),
        None,
        &env_lookup,
    ))
    .expect("load bag");

    let bag_debug = format!("{bag:?}");
    assert!(bag_debug.contains("DATABASE_URL"));
    assert!(bag_debug.contains("JWT_SIGNING_KEY"));
    assert!(bag_debug.contains("ServiceBinding"));
    assert!(!bag_debug.contains("top-secret-pass"));
    assert!(!bag_debug.contains("jwt-ultra-secret-signing-material"));

    let config_debug = format!("{config:?}");
    assert!(config_debug.contains("<redacted>"));
    assert!(!config_debug.contains("tok-super-secret-bearer-999"));
    assert!(!config_debug.contains("cf-secret-private-888"));

    let recorded = transport.recorded_requests();
    let req_debug = format!("{:?}", recorded[0]);
    assert!(!req_debug.contains("tok-super-secret-bearer-999"));
    assert!(!req_debug.contains("cf-secret-private-888"));
}

#[test]
fn bag_require_and_validate_required_fail_closed() {
    let (ctx, _clock) = test_ctx(2);
    let mut env_map = BTreeMap::new();
    env_map.insert(
        "DATABASE_URL".to_string(),
        "postgres://local/db".to_string(),
    );
    env_map.insert("JWT_SIGNING_KEY".to_string(), "signing-key-1".to_string());
    let env_lookup = |key: &str| env_map.get(key).cloned();

    let bag = futures_lite::future::block_on(SecretBag::load_with_providers(
        &manifest(),
        "prod",
        SecretBagConfig::default(),
        &ctx,
        None,
        None,
        &env_lookup,
    ))
    .expect("load from env fallback");

    assert_eq!(bag.get("DATABASE_URL"), Some("postgres://local/db"));
    assert_eq!(bag.get("UNKNOWN_KEY"), None);
    assert_eq!(
        bag.require("JWT_SIGNING_KEY").expect("present"),
        "signing-key-1"
    );

    let missing_err = bag.require("STRIPE_SECRET").expect_err("must fail closed");
    assert_eq!(
        missing_err,
        SecretBagError::MissingRequired {
            key: "STRIPE_SECRET".to_string(),
        }
    );

    bag.validate_required(&["DATABASE_URL", "JWT_SIGNING_KEY"])
        .expect("all required keys present");

    let missing_many = bag
        .validate_required(&["DATABASE_URL", "Z_MISSING", "A_MISSING"])
        .expect_err("must fail closed on missing keys");
    assert_eq!(
        missing_many,
        SecretBagError::MissingRequiredKeys {
            missing: vec!["A_MISSING".to_string(), "Z_MISSING".to_string()],
        }
    );
}

#[test]
fn bag_precedence_service_binding_wins_over_https_and_env() {
    let (ctx, _clock) = test_ctx(3);
    let binding_transport = ScriptedTransport::with_responses(vec![Ok(ok_resolve_response(&[
        ("DATABASE_URL", "from-service-binding-db"),
        ("JWT_SIGNING_KEY", "from-service-binding-jwt"),
    ]))]);
    let https_transport = ScriptedTransport::with_responses(vec![Ok(ok_resolve_response(&[
        ("DATABASE_URL", "from-https-db"),
        ("JWT_SIGNING_KEY", "from-https-jwt"),
    ]))]);

    let mut env_map = BTreeMap::new();
    env_map.insert(
        "SECRETS_VAULT_URL".to_string(),
        "https://vault.example.test".to_string(),
    );
    env_map.insert(
        "SECRETS_VAULT_TOKEN".to_string(),
        "scoped-tok-1".to_string(),
    );
    env_map.insert("DATABASE_URL".to_string(), "from-env-db".to_string());
    env_map.insert("JWT_SIGNING_KEY".to_string(), "from-env-jwt".to_string());
    let env_lookup = |key: &str| env_map.get(key).cloned();

    let bag = futures_lite::future::block_on(SecretBag::load_with_providers(
        &manifest(),
        "prod",
        SecretBagConfig::default(),
        &ctx,
        Some(&binding_transport),
        Some(&https_transport),
        &env_lookup,
    ))
    .expect("resolve via service binding");

    assert_eq!(bag.source(), SecretBagSource::ServiceBinding);
    assert_eq!(
        bag.require("DATABASE_URL").expect("db"),
        "from-service-binding-db"
    );
    assert_eq!(
        bag.require("JWT_SIGNING_KEY").expect("jwt"),
        "from-service-binding-jwt"
    );
    assert_eq!(binding_transport.call_count(), 1);
    assert_eq!(https_transport.call_count(), 0);

    let reqs = binding_transport.recorded_requests();
    assert_eq!(reqs[0].path, "/internal/vaults/acme-prod/secrets/resolve");
    assert_eq!(
        reqs[0].url,
        "https://internal/internal/vaults/acme-prod/secrets/resolve"
    );
    assert_eq!(
        reqs[0].bearer_token.as_deref().map(String::as_str),
        Some("scoped-tok-1")
    );
}

#[test]
fn bag_precedence_scoped_vault_token_wins_over_env_with_cf_access_headers() {
    let (ctx, _clock) = test_ctx(4);
    let https_transport = ScriptedTransport::with_responses(vec![Ok(ok_resolve_response(&[
        ("DATABASE_URL", "from-https-db"),
        ("JWT_SIGNING_KEY", "from-https-jwt"),
    ]))]);

    let mut env_map = BTreeMap::new();
    env_map.insert(
        "SECRETS_VAULT_URL".to_string(),
        "https://vault.example.test/".to_string(),
    );
    env_map.insert(
        "SECRETS_VAULT_TOKEN".to_string(),
        "scoped-tok-2".to_string(),
    );
    env_map.insert("CF_ACCESS_CLIENT_ID".to_string(), "cf-id-123".to_string());
    env_map.insert(
        "CF_ACCESS_CLIENT_SECRET".to_string(),
        "cf-sec-456".to_string(),
    );
    env_map.insert("DATABASE_URL".to_string(), "from-env-db".to_string());
    env_map.insert("JWT_SIGNING_KEY".to_string(), "from-env-jwt".to_string());
    let env_lookup = |key: &str| env_map.get(key).cloned();

    let bag = futures_lite::future::block_on(SecretBag::load_with_providers(
        &manifest(),
        "prod",
        SecretBagConfig::default(),
        &ctx,
        None,
        Some(&https_transport),
        &env_lookup,
    ))
    .expect("resolve via scoped vault token");

    assert_eq!(bag.source(), SecretBagSource::ScopedVaultToken);
    assert_eq!(bag.require("DATABASE_URL").expect("db"), "from-https-db");
    assert_eq!(
        bag.require("JWT_SIGNING_KEY").expect("jwt"),
        "from-https-jwt"
    );
    assert_eq!(https_transport.call_count(), 1);

    let reqs = https_transport.recorded_requests();
    assert_eq!(
        reqs[0].url,
        "https://vault.example.test/internal/vaults/acme-prod/secrets/resolve"
    );
    assert_eq!(
        reqs[0].bearer_token.as_deref().map(String::as_str),
        Some("scoped-tok-2")
    );
    assert_eq!(reqs[0].cf_access_headers.len(), 2);
    assert_eq!(reqs[0].cf_access_headers[0].0, "CF-Access-Client-Id");
    assert_eq!(reqs[0].cf_access_headers[0].1.as_str(), "cf-id-123");
    assert_eq!(reqs[0].cf_access_headers[1].0, "CF-Access-Client-Secret");
    assert_eq!(reqs[0].cf_access_headers[1].1.as_str(), "cf-sec-456");
}

#[test]
fn bag_precedence_env_fallback_used_when_vault_tiers_not_configured() {
    let (ctx, _clock) = test_ctx(5);
    let https_transport = ScriptedTransport::with_responses(vec![]);

    let mut env_map = BTreeMap::new();
    env_map.insert("DATABASE_URL".to_string(), "from-env-db".to_string());
    env_map.insert("JWT_SIGNING_KEY".to_string(), "from-env-jwt".to_string());
    let env_lookup = |key: &str| env_map.get(key).cloned();

    let bag = futures_lite::future::block_on(SecretBag::load_with_providers(
        &manifest(),
        "prod",
        SecretBagConfig::default(),
        &ctx,
        None,
        Some(&https_transport),
        &env_lookup,
    ))
    .expect("resolve via env fallback");

    assert_eq!(bag.source(), SecretBagSource::EnvironmentFallback);
    assert_eq!(bag.require("DATABASE_URL").expect("db"), "from-env-db");
    assert_eq!(bag.require("JWT_SIGNING_KEY").expect("jwt"), "from-env-jwt");
    assert_eq!(https_transport.call_count(), 0);
}

#[test]
fn bag_fails_closed_on_missing_keys_or_http_error() {
    let (ctx, _clock) = test_ctx(6);

    // Tier 3 missing one required key fails closed.
    let mut partial_env = BTreeMap::new();
    partial_env.insert("DATABASE_URL".to_string(), "only-db".to_string());
    let partial_lookup = |key: &str| partial_env.get(key).cloned();

    let env_err = futures_lite::future::block_on(SecretBag::load_with_providers(
        &manifest(),
        "prod",
        SecretBagConfig::default(),
        &ctx,
        None,
        None,
        &partial_lookup,
    ))
    .expect_err("env fallback must fail closed when a required key is missing");
    assert_eq!(
        env_err,
        SecretBagError::MissingRequiredKeys {
            missing: vec!["JWT_SIGNING_KEY".to_string()],
        }
    );

    // Tier 1 returning HTTP 200 without all manifest keys fails closed.
    let incomplete_binding = ScriptedTransport::with_responses(vec![Ok(ok_resolve_response(&[(
        "DATABASE_URL",
        "only-db",
    )]))]);
    let full_env_lookup = |key: &str| match key {
        "DATABASE_URL" => Some("fallback-db".to_string()),
        "JWT_SIGNING_KEY" => Some("fallback-jwt".to_string()),
        _ => None,
    };
    let missing_resp_err = futures_lite::future::block_on(SecretBag::load_with_providers(
        &manifest(),
        "prod",
        SecretBagConfig::default(),
        &ctx,
        Some(&incomplete_binding),
        None,
        &full_env_lookup,
    ))
    .expect_err("incomplete vault response must fail closed");
    assert_eq!(
        missing_resp_err,
        SecretBagError::MissingRequiredKeys {
            missing: vec!["JWT_SIGNING_KEY".to_string()],
        }
    );

    // Tier 1 returning HTTP 403 fails closed and does NOT fall back to env.
    let forbidden_binding =
        ScriptedTransport::with_responses(vec![Ok(SecretResolveHttpResponse {
            status: 403,
            body: Zeroizing::new(json!({ "error": "scope denied" }).to_string()),
        })]);
    let http_err = futures_lite::future::block_on(SecretBag::load_with_providers(
        &manifest(),
        "prod",
        SecretBagConfig::default(),
        &ctx,
        Some(&forbidden_binding),
        None,
        &full_env_lookup,
    ))
    .expect_err("HTTP 403 must fail closed without falling back");
    assert_eq!(
        http_err,
        SecretBagError::HttpStatus {
            status: 403,
            message: "scope denied".to_string(),
        }
    );
}

#[test]
fn bag_live_refresh_respects_injected_clock_and_ttl() {
    let (ctx, clock) = test_ctx(7);
    let config = SecretBagConfig::default().with_refresh_ttl(Duration::from_secs(60));
    let transport = ScriptedTransport::with_responses(vec![
        Ok(ok_resolve_response(&[
            ("DATABASE_URL", "postgres://v1"),
            ("JWT_SIGNING_KEY", "jwt-v1"),
        ])),
        Ok(ok_resolve_response(&[
            ("DATABASE_URL", "postgres://v2"),
            ("JWT_SIGNING_KEY", "jwt-v2"),
        ])),
        Ok(ok_resolve_response(&[
            ("DATABASE_URL", "postgres://v3"),
            ("JWT_SIGNING_KEY", "jwt-v3"),
        ])),
        Err(SecretBagError::Transport(
            "vault temporarily unreachable".to_string(),
        )),
    ]);
    let env_lookup = |_key: &str| None;

    let mut bag = futures_lite::future::block_on(SecretBag::load_with_providers(
        &manifest(),
        "prod",
        config,
        &ctx,
        Some(&transport),
        None,
        &env_lookup,
    ))
    .expect("initial load");

    assert_eq!(bag.require("JWT_SIGNING_KEY").expect("v1"), "jwt-v1");
    assert_eq!(bag.loaded_at(), Duration::ZERO);
    assert!(!bag.is_stale(&ctx));
    assert_eq!(transport.call_count(), 1);

    // Advance 30s (still below 60s TTL): refresh_if_stale is a no-op.
    clock.advance(Duration::from_secs(30));
    assert!(!bag.is_stale(&ctx));
    let refreshed = futures_lite::future::block_on(bag.refresh_if_stale_with_providers(
        &manifest(),
        "prod",
        &ctx,
        Some(&transport),
        None,
        &env_lookup,
    ))
    .expect("fresh skip");
    assert!(!refreshed);
    assert_eq!(transport.call_count(), 1);
    assert_eq!(bag.require("JWT_SIGNING_KEY").expect("still v1"), "jwt-v1");

    // Advance another 30s (total 60s == TTL): bag is stale and refreshes to v2.
    clock.advance(Duration::from_secs(30));
    assert!(bag.is_stale(&ctx));
    let refreshed = futures_lite::future::block_on(bag.refresh_if_stale_with_providers(
        &manifest(),
        "prod",
        &ctx,
        Some(&transport),
        None,
        &env_lookup,
    ))
    .expect("stale refresh");
    assert!(refreshed);
    assert_eq!(transport.call_count(), 2);
    assert_eq!(bag.require("DATABASE_URL").expect("v2 db"), "postgres://v2");
    assert_eq!(bag.require("JWT_SIGNING_KEY").expect("v2 jwt"), "jwt-v2");
    assert_eq!(bag.loaded_at(), Duration::from_secs(60));
    assert!(!bag.is_stale(&ctx));

    // Explicit refresh updates immediately even before TTL expires.
    clock.advance(Duration::from_secs(5));
    futures_lite::future::block_on(bag.refresh_with_providers(
        &manifest(),
        "prod",
        &ctx,
        Some(&transport),
        None,
        &env_lookup,
    ))
    .expect("forced refresh");
    assert_eq!(transport.call_count(), 3);
    assert_eq!(bag.require("JWT_SIGNING_KEY").expect("v3 jwt"), "jwt-v3");
    assert_eq!(bag.loaded_at(), Duration::from_secs(65));

    // Failed refresh preserves existing bag contents.
    let err = futures_lite::future::block_on(bag.refresh_with_providers(
        &manifest(),
        "prod",
        &ctx,
        Some(&transport),
        None,
        &env_lookup,
    ))
    .expect_err("transport error must fail refresh");
    assert!(matches!(err, SecretBagError::Transport(_)));
    assert_eq!(bag.require("JWT_SIGNING_KEY").expect("v3 intact"), "jwt-v3");
}

struct HandlerBridgeTransport {
    handler: Arc<
        SecretsServiceHandler<MemorySecretVaultStore, MemoryAuditStream, MemoryTokenPolicyStore>,
    >,
    ctx: foundation_context::Ctx,
}

#[async_trait::async_trait]
impl SecretBagTransport for HandlerBridgeTransport {
    async fn resolve(
        &self,
        request: SecretResolveHttpRequest,
    ) -> Result<SecretResolveHttpResponse, SecretBagError> {
        let auth_header = request
            .bearer_token
            .as_ref()
            .map(|token| format!("Bearer {}", token.as_str()));
        let response = self
            .handler
            .dispatch(
                "POST",
                &request.path,
                auth_header.as_deref(),
                request.body_json.as_bytes(),
                &self.ctx,
            )
            .await;
        Ok(SecretResolveHttpResponse {
            status: response.status,
            body: Zeroizing::new(response.body.to_string()),
        })
    }
}

#[test]
fn bag_end_to_end_with_secrets_service_handler() {
    let (ctx, _clock) = test_ctx(8);
    let store = Arc::new(MemorySecretVaultStore::new());
    let audit = Arc::new(MemoryAuditStream::new(AuditStreamConfig::default()));
    let policy = Arc::new(MemoryTokenPolicyStore::new());
    let manager = Arc::new(SecretVaultManager::new(
        Arc::clone(&store),
        Arc::clone(&audit),
        ctx.clone(),
    ));
    let vault_name = VaultName::new("acme-prod").expect("vault name");
    let sealer = test_sealer("kek-v1", 0x44, &ctx);
    manager
        .register_vault_sealer(vault_name.clone(), sealer, Vec::new())
        .expect("register sealer");

    futures_lite::future::block_on(async {
        manager
            .create_vault(
                "owner",
                vault_name.clone(),
                Some("prod".to_string()),
                Some("kek-v1".to_string()),
            )
            .await
            .expect("create vault");
        let vault = manager.open_vault(&vault_name).await.expect("open vault");
        vault
            .put_secret(
                "owner",
                &SecretScope::new("db").expect("scope"),
                &SecretName::new("url").expect("name"),
                &SecretValue::new("postgres://prod-vault/app"),
            )
            .await
            .expect("put db url");
        vault
            .put_secret(
                "owner",
                &SecretScope::new("auth").expect("scope"),
                &SecretName::new("jwt_signing_key").expect("name"),
                &SecretValue::new("prod-jwt-secret-key"),
            )
            .await
            .expect("put jwt key");

        let mut scopes = BTreeSet::new();
        scopes.insert("db".to_string());
        scopes.insert("auth".to_string());
        let issued = mint_token(
            vault_name.clone(),
            "auth-worker",
            ScopeAccess::Selected(scopes),
            &TokenPolicyConfig::default(),
            &ctx,
        )
        .expect("mint token");
        policy
            .create_token(&issued.record)
            .await
            .expect("store token");

        let handler = Arc::new(SecretsServiceHandler::new(
            Arc::clone(&manager),
            Arc::clone(&policy),
            &SecretValue::new("owner-master-token"),
            TokenPolicyConfig::default(),
            AuditStreamConfig::default(),
        ));
        let bridge = HandlerBridgeTransport {
            handler,
            ctx: ctx.clone(),
        };
        let config = SecretBagConfig::default().with_vault_token(issued.raw_token.expose());
        let env_lookup = |_key: &str| None;

        let bag = SecretBag::load_with_providers(
            &manifest(),
            "prod",
            config,
            &ctx,
            Some(&bridge),
            None,
            &env_lookup,
        )
        .await
        .expect("resolve bag through SecretsServiceHandler");

        assert_eq!(bag.source(), SecretBagSource::ServiceBinding);
        assert_eq!(
            bag.require("DATABASE_URL").expect("db"),
            "postgres://prod-vault/app"
        );
        assert_eq!(
            bag.require("JWT_SIGNING_KEY").expect("jwt"),
            "prod-jwt-secret-key"
        );
    });
}

#[test]
fn bag_rejects_non_loopback_insecure_http_and_allows_loopback_or_opt_in() {
    let (ctx, _clock) = test_ctx(9);
    let env_lookup = |_key: &str| None;

    for rejected_url in [
        "http://vault.example.test",
        "http://localhost.evil.test:8787",
        "http://localhost@evil.test:8787",
        "http://[::1].evil.test:8787",
    ] {
        let transport = ScriptedTransport::with_responses(vec![]);
        let config = SecretBagConfig::default()
            .with_vault_url(rejected_url)
            .with_vault_token("scoped-tok-http");
        let err = futures_lite::future::block_on(SecretBag::load_with_providers(
            &manifest(),
            "prod",
            config,
            &ctx,
            None,
            Some(&transport),
            &env_lookup,
        ))
        .expect_err("non-loopback http:// URL must be rejected by default");
        assert!(
            matches!(err, SecretBagError::Configuration(_)),
            "expected Configuration error for {rejected_url}, got {err:?}"
        );
        assert_eq!(transport.call_count(), 0);
    }

    for loopback_url in [
        "http://localhost:8787",
        "http://127.0.0.1:8787",
        "http://[::1]:8787",
    ] {
        let transport = ScriptedTransport::with_responses(vec![Ok(ok_resolve_response(&[
            ("DATABASE_URL", "postgres://loopback/db"),
            ("JWT_SIGNING_KEY", "loopback-jwt"),
        ]))]);
        let config = SecretBagConfig::default()
            .with_vault_url(loopback_url)
            .with_vault_token("scoped-tok-loopback");
        let bag = futures_lite::future::block_on(SecretBag::load_with_providers(
            &manifest(),
            "prod",
            config,
            &ctx,
            None,
            Some(&transport),
            &env_lookup,
        ))
        .expect("loopback http:// URL must be allowed");
        assert_eq!(bag.source(), SecretBagSource::ScopedVaultToken);
        assert_eq!(transport.call_count(), 1);
    }

    let transport = ScriptedTransport::with_responses(vec![Ok(ok_resolve_response(&[
        ("DATABASE_URL", "postgres://opt-in/db"),
        ("JWT_SIGNING_KEY", "opt-in-jwt"),
    ]))]);
    let opt_in_config = SecretBagConfig::default()
        .with_vault_url("http://vault.internal:8080")
        .with_vault_token("scoped-tok-opt-in")
        .with_allow_insecure_http(true);
    let bag = futures_lite::future::block_on(SecretBag::load_with_providers(
        &manifest(),
        "prod",
        opt_in_config,
        &ctx,
        None,
        Some(&transport),
        &env_lookup,
    ))
    .expect("explicit allow_insecure_http must permit non-loopback http:// URL");
    assert_eq!(bag.source(), SecretBagSource::ScopedVaultToken);
    assert_eq!(transport.call_count(), 1);
}

#[test]
fn bag_fails_closed_on_partial_tier2_config_without_env_fallback() {
    let (ctx, _clock) = test_ctx(10);
    let transport = ScriptedTransport::with_responses(vec![]);

    let url_only_lookup = |key: &str| match key {
        "SECRETS_VAULT_URL" => Some("https://vault.example.test".to_string()),
        "DATABASE_URL" => Some("fallback-db".to_string()),
        "JWT_SIGNING_KEY" => Some("fallback-jwt".to_string()),
        _ => None,
    };
    let url_only_err = futures_lite::future::block_on(SecretBag::load_with_providers(
        &manifest(),
        "prod",
        SecretBagConfig::default(),
        &ctx,
        None,
        Some(&transport),
        &url_only_lookup,
    ))
    .expect_err("URL without token must fail closed instead of falling back to env");
    assert!(matches!(url_only_err, SecretBagError::Configuration(_)));

    let token_only_lookup = |key: &str| match key {
        "SECRETS_VAULT_TOKEN" => Some("scoped-tok-only".to_string()),
        "DATABASE_URL" => Some("fallback-db".to_string()),
        "JWT_SIGNING_KEY" => Some("fallback-jwt".to_string()),
        _ => None,
    };
    let token_only_err = futures_lite::future::block_on(SecretBag::load_with_providers(
        &manifest(),
        "prod",
        SecretBagConfig::default(),
        &ctx,
        None,
        Some(&transport),
        &token_only_lookup,
    ))
    .expect_err("token without URL must fail closed instead of falling back to env");
    assert!(matches!(token_only_err, SecretBagError::Configuration(_)));
    assert_eq!(transport.call_count(), 0);
}
