//! Native Rust acceptance and unit tests for TenantApp Two.
//!
//! Covers embedded sign-in strategy rendering, PKCE transaction minting,
//! popup `postMessage` origin safety, JWKS verification, local RBAC CRUD,
//! and cross-tenant isolation without network access or global clocks.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine as _;
use cf_hybrid_tenantapp_two::app::{
    authenticate_api_token, dispatch_api_route, dispatch_public_route, extract_cookie,
    finalize_popup_callback, handle_embed_home, handle_embed_session_verify,
    handle_sign_in_methods_unavailable,
};
use cf_hybrid_tenantapp_two::config::AppConfig;
use cf_hybrid_tenantapp_two::local_authz::LocalAuthzStore;
use cf_hybrid_tenantapp_two::oidc::{
    sign_tx_cookie, PendingOidcTx, TokenExchangeResponse, OIDC_TX_COOKIE, SESSION_COOKIE,
};
use ed25519_compact::{KeyPair, Seed};
use foundation_context::{Clock, Ctx, MonotonicClock};
use serde_json::{json, Value};
use url::Url;

const ISSUER: &str = "https://auth.example.test";
const APP_URL: &str = "https://two.tenant.test";
const CLIENT_ID: &str = "tenantapp-two-client";
const TENANT_ID: &str = "tenant-two";
const STATE_SECRET: &str = "tenantapp-two-state-secret-32-bytes";
const KID: &str = "auth-core-ed25519-v1";
const FIXED_NOW: i64 = 1_767_350_000;

struct FixedClock {
    now_secs: i64,
    mono: MonotonicClock,
}

impl Clock for FixedClock {
    fn now(&self) -> Instant {
        self.mono.now()
    }

    fn elapsed(&self) -> Duration {
        Duration::ZERO
    }

    fn wall_now(&self) -> SystemTime {
        UNIX_EPOCH + Duration::from_secs(u64::try_from(self.now_secs).unwrap_or(0))
    }
}

fn test_ctx(now_secs: i64) -> Ctx {
    let clock = Arc::new(FixedClock {
        now_secs,
        mono: MonotonicClock::new(),
    });
    Ctx::with_seed(clock, 0x51A7_E002)
}

fn test_config(extra: &[(&str, &str)]) -> AppConfig {
    let mut vars: HashMap<&str, &str> = HashMap::from([
        ("AUTH_ISSUER_URL", ISSUER),
        ("APP_BASE_URL", APP_URL),
        ("OIDC_CLIENT_ID", CLIENT_ID),
        ("TENANT_ID", TENANT_ID),
        ("TENANT_NAME", "TenantApp Two"),
        ("APP_STATE_SECRET", STATE_SECRET),
    ]);
    for &(k, v) in extra {
        vars.insert(k, v);
    }
    let req_url = Url::parse(&format!("{APP_URL}/")).expect("valid url");
    AppConfig::load_with(&req_url, |name| vars.get(name).map(|v| (*v).to_string()))
        .expect("config should load")
}

struct TestIssuer {
    keypair: KeyPair,
    jwks_json: String,
}

impl TestIssuer {
    fn new(seed_byte: u8) -> Self {
        let keypair = KeyPair::from_seed(Seed::new([seed_byte; 32]));
        let x = URL_SAFE_NO_PAD.encode(keypair.pk.as_ref());
        let jwks = json!({
            "keys": [{
                "kty": "OKP",
                "crv": "Ed25519",
                "use": "sig",
                "kid": KID,
                "alg": "EdDSA",
                "x": x,
            }]
        });
        Self {
            keypair,
            jwks_json: jwks.to_string(),
        }
    }

    fn sign(&self, claims: &Value) -> String {
        let header = json!({ "alg": "EdDSA", "typ": "JWT", "kid": KID });
        let h = URL_SAFE_NO_PAD.encode(serde_json::to_vec(&header).expect("header json"));
        let p = URL_SAFE_NO_PAD.encode(serde_json::to_vec(claims).expect("claims json"));
        let input = format!("{h}.{p}");
        let sig = self.keypair.sk.sign(input.as_bytes(), None);
        let s = URL_SAFE_NO_PAD.encode(sig.as_ref());
        format!("{input}.{s}")
    }

    fn access_token(&self, sub: &str, email: &str, tenant_id: &str, issuer_roles: &[&str]) -> String {
        self.sign(&json!({
            "iss": ISSUER,
            "sub": sub,
            "aud": CLIENT_ID,
            "exp": FIXED_NOW + 900,
            "iat": FIXED_NOW,
            "email": email,
            "tenant_id": tenant_id,
            "roles": issuer_roles,
            "token_use": "tenant_access",
        }))
    }

    fn id_token(&self, sub: &str, email: &str, tenant_id: &str, nonce: &str) -> String {
        self.sign(&json!({
            "iss": ISSUER,
            "sub": sub,
            "aud": CLIENT_ID,
            "exp": FIXED_NOW + 900,
            "iat": FIXED_NOW,
            "email": email,
            "tenant_id": tenant_id,
            "nonce": nonce,
        }))
    }
}

#[test]
fn embed_page_renders_all_three_strategies_and_csp() {
    let config = test_config(&[]);
    let store = LocalAuthzStore::from_config(&config).expect("store");
    let page = handle_embed_home(&config, &store, None);
    assert_eq!(page.status, 200);
    assert!(page.body.contains("Inline Component"));
    assert!(page.body.contains("Hosted Popup"));
    assert!(page.body.contains("Sandboxed Iframe"));
    assert!(page.body.contains("sandbox=\"allow-scripts allow-forms allow-same-origin\""));
    assert!(page.body.contains("role=\"tablist\""));
    let csp = page.header("Content-Security-Policy").expect("csp header");
    assert!(csp.contains(&format!("frame-src {ISSUER}")));
    assert!(csp.contains(&format!("connect-src 'self' {ISSUER}")));
    assert!(csp.contains("frame-ancestors 'none'"));
}

#[test]
fn embed_config_and_tx_hide_code_verifier() {
    let config = test_config(&[]);
    let ctx = test_ctx(FIXED_NOW);
    let cfg_url = Url::parse(&format!("{APP_URL}/api/embed/config")).expect("url");
    let cfg_resp = dispatch_public_route(&config, "GET", "/api/embed/config", &cfg_url, &[], &ctx)
        .expect("embed config");
    assert_eq!(cfg_resp.status, 200);
    let cfg_json = cfg_resp.json().expect("json");
    assert_eq!(cfg_json["tenant_id"], TENANT_ID);
    assert_eq!(
        cfg_json["upstream_sign_in_methods_url"],
        format!("{ISSUER}/api/auth/sign-in-methods?tenant={TENANT_ID}&client_id={CLIENT_ID}")
    );
    assert_eq!(cfg_json["strategies"].as_array().expect("array").len(), 3);

    let tx_url = Url::parse(&format!("{APP_URL}/api/embed/tx")).expect("url");
    let tx_resp = dispatch_public_route(&config, "POST", "/api/embed/tx", &tx_url, b"{}", &ctx)
        .expect("embed tx");
    assert_eq!(tx_resp.status, 200);
    let tx_json = tx_resp.json().expect("json");
    assert!(tx_json.get("code_verifier").is_none());
    assert_eq!(tx_json["code_challenge_method"], "S256");
    let popup_url = tx_json["popup_authorize_url"].as_str().expect("popup url");
    assert!(popup_url.contains("popup-callback"));
    let set_cookie = tx_resp.header("Set-Cookie").expect("tx cookie");
    assert!(set_cookie.contains(&format!("{OIDC_TX_COOKIE}=")));
    assert!(set_cookie.contains("HttpOnly"));
}

#[test]
fn embed_session_verify_requires_tx_cookie_and_valid_tokens() {
    let config = test_config(&[("LOCAL_ADMIN_EMAILS", "admin@two.test")]);
    let store = LocalAuthzStore::from_config(&config).expect("store");
    let issuer = TestIssuer::new(31);
    let ctx = test_ctx(FIXED_NOW);

    let tx_url = Url::parse(&format!("{APP_URL}/api/embed/tx")).expect("url");
    let tx_resp = dispatch_public_route(&config, "POST", "/api/embed/tx", &tx_url, b"{}", &ctx)
        .expect("tx");
    let nonce = tx_resp.json().expect("json")["nonce"]
        .as_str()
        .expect("nonce")
        .to_string();
    let cookie_pair = tx_resp
        .header("Set-Cookie")
        .expect("set-cookie")
        .split(';')
        .next()
        .expect("pair")
        .to_string();

    let body = json!({
        "access_token": issuer.access_token("u-admin", "admin@two.test", TENANT_ID, &[]),
        "id_token": issuer.id_token("u-admin", "admin@two.test", TENANT_ID, &nonce),
    })
    .to_string();

    // Missing tx cookie fails closed to prevent login CSRF.
    let no_cookie = handle_embed_session_verify(
        &config,
        &store,
        &issuer.jwks_json,
        None,
        body.as_bytes(),
        FIXED_NOW,
    );
    assert_eq!(no_cookie.status, 400);

    // Valid tx cookie and tokens succeed and set HttpOnly session cookie.
    let ok = handle_embed_session_verify(
        &config,
        &store,
        &issuer.jwks_json,
        Some(&cookie_pair),
        body.as_bytes(),
        FIXED_NOW,
    );
    assert_eq!(ok.status, 200);
    assert_eq!(ok.json().expect("json")["local_roles"], json!(["app_admin"]));
    assert!(ok
        .headers_named("Set-Cookie")
        .iter()
        .any(|c| c.contains(&format!("{SESSION_COOKIE}="))));

    // Wrong tenant token fails closed with 403.
    let wrong_tenant_body = json!({
        "access_token": issuer.access_token("u-admin", "admin@two.test", "tenant-one", &["tenant_owner"]),
        "id_token": issuer.id_token("u-admin", "admin@two.test", "tenant-one", &nonce),
    })
    .to_string();
    let cross = handle_embed_session_verify(
        &config,
        &store,
        &issuer.jwks_json,
        Some(&cookie_pair),
        wrong_tenant_body.as_bytes(),
        FIXED_NOW,
    );
    assert_eq!(cross.status, 403);
}

#[test]
fn popup_callback_posts_to_exact_origin_without_wildcard() {
    let config = test_config(&[]);
    let issuer = TestIssuer::new(41);
    let tx = PendingOidcTx {
        state: "popup-state-123".to_string(),
        code_verifier: "secret-verifier".to_string(),
        nonce: "popup-nonce".to_string(),
        return_to: "/".to_string(),
        exp: FIXED_NOW + 300,
    };
    let tokens = TokenExchangeResponse {
        access_token: issuer.access_token("u-two", "member@two.test", TENANT_ID, &[]),
        id_token: issuer.id_token("u-two", "member@two.test", TENANT_ID, "popup-nonce"),
        token_type: "Bearer".to_string(),
        expires_in: 900,
        scope: "openid profile email".to_string(),
    };
    let resp = finalize_popup_callback(&config, &issuer.jwks_json, &tokens, &tx, FIXED_NOW);
    assert_eq!(resp.status, 200);
    assert!(resp.body.contains("const targetOrigin = \"https://two.tenant.test\""));
    assert!(!resp.body.contains("postMessage(message, '*')"));
    assert!(!resp.body.contains("postMessage(message, \"*\")"));
    assert!(resp.body.contains("popup-state-123"));
    assert!(resp
        .headers_named("Set-Cookie")
        .iter()
        .any(|c| c.contains(&format!("{SESSION_COOKIE}="))));

    // Verify helper handles signed tx cookie extraction cleanly.
    let signed = sign_tx_cookie(&tx, STATE_SECRET).expect("signed");
    let hdr = format!("{OIDC_TX_COOKIE}={signed}");
    assert_eq!(extract_cookie(Some(&hdr), OIDC_TX_COOKIE), Some(signed));
}

#[test]
fn sign_in_methods_unavailable_returns_honest_501() {
    let config = test_config(&[]);
    let resp = handle_sign_in_methods_unavailable(&config, Some(404));
    assert_eq!(resp.status, 501);
    let body = resp.json().expect("json");
    assert_eq!(body["available"], false);
    assert_eq!(body["reason"], "sign_in_methods_api_unavailable");
    assert_eq!(body["upstream_status"], 404);
}

#[test]
fn local_admin_rbac_and_cross_tenant_isolation_match_tenant_contract() {
    let config = test_config(&[("LOCAL_ADMIN_EMAILS", "owner@two.test")]);
    let mut store = LocalAuthzStore::from_config(&config).expect("store");
    let issuer = TestIssuer::new(53);

    // Tenant One token rejected with 403.
    let tenant_one_tok = issuer.access_token("u-owner", "owner@two.test", "tenant-one", &[]);
    assert_eq!(
        authenticate_api_token(&config, &issuer.jwks_json, Some(&tenant_one_tok), FIXED_NOW)
            .expect_err("wrong tenant")
            .status,
        403
    );

    // Global Auth Core role alone grants zero local permissions.
    let global_tok = issuer.access_token(
        "u-global",
        "global@authcore.test",
        TENANT_ID,
        &["platform_super_admin"],
    );
    let global_claims =
        authenticate_api_token(&config, &issuer.jwks_json, Some(&global_tok), FIXED_NOW)
            .expect("valid jwt");
    assert_eq!(
        dispatch_api_route(
            &config,
            &mut store,
            "GET",
            "/api/local-admin/roles",
            &[],
            &global_claims,
        )
        .status,
        403
    );

    // Local admin manages members and billing auditor sees only billing resource.
    let admin_tok = issuer.access_token("u-owner", "owner@two.test", TENANT_ID, &[]);
    let admin_claims =
        authenticate_api_token(&config, &issuer.jwks_json, Some(&admin_tok), FIXED_NOW)
            .expect("admin claims");
    let add_auditor = json!({
        "id": "mbr-auditor",
        "email": "auditor@two.test",
        "roles": ["billing_auditor"]
    })
    .to_string();
    assert_eq!(
        dispatch_api_route(
            &config,
            &mut store,
            "POST",
            "/api/local-admin/members",
            add_auditor.as_bytes(),
            &admin_claims,
        )
        .status,
        200
    );

    let auditor_tok = issuer.access_token("u-auditor", "auditor@two.test", TENANT_ID, &[]);
    let auditor_claims =
        authenticate_api_token(&config, &issuer.jwks_json, Some(&auditor_tok), FIXED_NOW)
            .expect("auditor claims");
    let res = dispatch_api_route(
        &config,
        &mut store,
        "GET",
        "/api/local-admin/resources",
        &[],
        &auditor_claims,
    );
    assert_eq!(res.status, 200);
    let ids: Vec<String> = res.json().expect("json")["resources"]
        .as_array()
        .expect("array")
        .iter()
        .map(|item| item["id"].as_str().expect("id").to_string())
        .collect();
    assert_eq!(ids, vec!["res-revenue".to_string()]);
    assert_eq!(
        dispatch_api_route(
            &config,
            &mut store,
            "GET",
            "/api/tenant/data",
            &[],
            &auditor_claims,
        )
        .status,
        403
    );

    // Health endpoint reports embedded mode and strategies.
    let ctx = test_ctx(FIXED_NOW);
    let health = dispatch_public_route(
        &config,
        "GET",
        "/health",
        &Url::parse(&format!("{APP_URL}/health")).expect("url"),
        &[],
        &ctx,
    )
    .expect("health");
    assert_eq!(health.status, 200);
    assert_eq!(health.json().expect("json")["app"], "tenantapp-two");
    assert_eq!(health.json().expect("json")["auth_mode"], "embedded");
    assert_eq!(health.json().expect("json")["isolated_app_vault"], true);
    assert_eq!(health.json().expect("json")["app_vault_binding"], "APP_VAULT");
    assert_eq!(
        health.json().expect("json")["zero_shared_bindings_with_auth_core"],
        true
    );
}

fn assert_no_emoji(html: &str) {
    for ch in html.chars() {
        let code = ch as u32;
        assert!(
            !(0x1F000..=0x1FAFF).contains(&code)
                && !(0x2600..=0x27BF).contains(&code)
                && code != 0xFE0F
                && code != 0x200D,
            "unexpected emoji code point U+{code:X}"
        );
    }
}

fn assert_no_external_cdn(html: &str) {
    let lower = html.to_ascii_lowercase();
    for forbidden in [
        "fonts.googleapis.com",
        "fonts.gstatic.com",
        "cdn.jsdelivr.net",
        "unpkg.com",
        "cdnjs.cloudflare.com",
        "<script src=\"http",
        "<link rel=\"stylesheet\" href=\"http",
    ] {
        assert!(!lower.contains(forbidden), "unexpected external asset: {forbidden}");
    }
}

#[test]
fn isolated_app_vault_redacts_encrypts_rotates_deletes_and_gates_non_admins() {
    use cf_hybrid_tenantapp_two::app::{dispatch_vault_route, VaultRequest};
    use cf_hybrid_tenantapp_two::local_vault::{
        open_secret_value, LocalVaultStore, MASKED_SECRET_VALUE,
    };

    let config = test_config(&[
        ("LOCAL_ADMIN_EMAILS", "owner@two.test"),
        ("APP_VAULT_KEY", "distinct-tenantapp-two-vault-master-key"),
    ]);
    let mut store = LocalAuthzStore::from_config(&config).expect("store");
    let mut vault = LocalVaultStore::from_config(&config);
    let issuer = TestIssuer::new(79);
    let ctx = test_ctx(FIXED_NOW);

    let admin_tok = issuer.access_token("u-owner", "owner@two.test", TENANT_ID, &[]);
    let admin_claims =
        authenticate_api_token(&config, &issuer.jwks_json, Some(&admin_tok), FIXED_NOW)
            .expect("admin claims");

    let raw_secret = "sk_live_versa_ultra_secret_value_1122";
    let create_body = json!({
        "key": "treasury_webhook_secret",
        "category": "Webhook",
        "value": raw_secret,
    })
    .to_string();
    let created = dispatch_vault_route(
        &config,
        &store,
        &mut vault,
        VaultRequest {
            method: "POST",
            path: "/api/local-admin/vault",
            body_bytes: create_body.as_bytes(),
        },
        &admin_claims,
        &ctx,
    )
    .expect("vault route matched");
    assert_eq!(created.status, 200);
    assert!(!created.body.contains(raw_secret));
    let cj = created.json().expect("json");
    assert_eq!(cj["secret"]["key"], "TREASURY_WEBHOOK_SECRET");
    assert_eq!(cj["secret"]["masked_value"], MASKED_SECRET_VALUE);
    assert_eq!(cj["secret"]["status"], "active");
    assert_eq!(cj["secret"]["version"], 1);

    let sealed = vault
        .sealed_record("TREASURY_WEBHOOK_SECRET")
        .expect("sealed record");
    assert!(!sealed.ciphertext_b64.contains(raw_secret));
    let decrypted = open_secret_value(vault.vault_key(), TENANT_ID, sealed).expect("decrypt");
    assert_eq!(decrypted.as_slice(), raw_secret.as_bytes());
    assert!(open_secret_value(vault.vault_key(), "tenant-one", sealed).is_err());

    let listed = dispatch_vault_route(
        &config,
        &store,
        &mut vault,
        VaultRequest {
            method: "GET",
            path: "/api/local-admin/vault",
            body_bytes: &[],
        },
        &admin_claims,
        &ctx,
    )
    .expect("vault list matched");
    assert_eq!(listed.status, 200);
    assert!(!listed.body.contains(raw_secret));
    assert_eq!(
        listed.json().expect("json")["secrets"][0]["masked_value"],
        MASKED_SECRET_VALUE
    );

    let rotated_secret = "sk_live_versa_rotated_secret_7788";
    let rotate_body = json!({
        "key": "TREASURY_WEBHOOK_SECRET",
        "category": "Webhook",
        "value": rotated_secret,
    })
    .to_string();
    let rotated = dispatch_vault_route(
        &config,
        &store,
        &mut vault,
        VaultRequest {
            method: "POST",
            path: "/api/local-admin/vault",
            body_bytes: rotate_body.as_bytes(),
        },
        &admin_claims,
        &ctx,
    )
    .expect("vault rotate matched");
    assert_eq!(rotated.status, 200);
    assert!(!rotated.body.contains(rotated_secret));
    assert_eq!(rotated.json().expect("json")["secret"]["status"], "rotated");
    assert_eq!(rotated.json().expect("json")["secret"]["version"], 2);

    // Non-admin roles (viewer, global super admin, custom non-app_admin role) get 403.
    let viewer_body = json!({
        "id": "mbr-viewer",
        "email": "viewer@two.test",
        "roles": ["viewer"]
    })
    .to_string();
    assert_eq!(
        dispatch_api_route(
            &config,
            &mut store,
            "POST",
            "/api/local-admin/members",
            viewer_body.as_bytes(),
            &admin_claims,
        )
        .status,
        200
    );
    let custom_role = json!({
        "id": "custom_vault_attempt",
        "name": "Custom Vault Attempt",
        "permissions": ["vault:read", "vault:write"]
    })
    .to_string();
    assert_eq!(
        dispatch_api_route(
            &config,
            &mut store,
            "POST",
            "/api/local-admin/roles",
            custom_role.as_bytes(),
            &admin_claims,
        )
        .status,
        200
    );
    let custom_member = json!({
        "id": "mbr-custom",
        "email": "custom@two.test",
        "roles": ["custom_vault_attempt"]
    })
    .to_string();
    assert_eq!(
        dispatch_api_route(
            &config,
            &mut store,
            "POST",
            "/api/local-admin/members",
            custom_member.as_bytes(),
            &admin_claims,
        )
        .status,
        200
    );

    for (sub, email, issuer_roles) in [
        ("u-viewer", "viewer@two.test", &[][..]),
        ("u-global", "global@authcore.test", &["platform_super_admin", "tenant_owner"][..]),
        ("u-custom", "custom@two.test", &[][..]),
    ] {
        let tok = issuer.access_token(sub, email, TENANT_ID, issuer_roles);
        let claims = authenticate_api_token(&config, &issuer.jwks_json, Some(&tok), FIXED_NOW)
            .expect("valid jwt");
        for (method, path, body) in [
            ("GET", "/api/local-admin/vault", &[][..]),
            ("POST", "/api/local-admin/vault", create_body.as_bytes()),
            ("DELETE", "/api/local-admin/vault/TREASURY_WEBHOOK_SECRET", &[][..]),
        ] {
            let denied = dispatch_vault_route(
                &config,
                &store,
                &mut vault,
                VaultRequest {
                    method,
                    path,
                    body_bytes: body,
                },
                &claims,
                &ctx,
            )
                .expect("vault route matched");
            assert_eq!(denied.status, 403, "expected 403 for {email} on {method} {path}");
        }
    }

    let deleted = dispatch_vault_route(
        &config,
        &store,
        &mut vault,
        VaultRequest {
            method: "DELETE",
            path: "/api/local-admin/vault/TREASURY_WEBHOOK_SECRET",
            body_bytes: &[],
        },
        &admin_claims,
        &ctx,
    )
    .expect("vault delete");
    assert_eq!(deleted.status, 200);
    assert!(!deleted.body.contains(rotated_secret));

    let missing = dispatch_vault_route(
        &config,
        &store,
        &mut vault,
        VaultRequest {
            method: "DELETE",
            path: "/api/local-admin/vault/TREASURY_WEBHOOK_SECRET",
            body_bytes: &[],
        },
        &admin_claims,
        &ctx,
    )
    .expect("vault repeat delete");
    assert_eq!(missing.status, 404);
}

#[test]
fn versa_obsidian_and_admin_vault_templates_match_contracts() {
    let config = test_config(&[("LOCAL_ADMIN_EMAILS", "owner@two.test")]);
    let store = LocalAuthzStore::from_config(&config).expect("store");
    let issuer = TestIssuer::new(89);
    let ctx = test_ctx(FIXED_NOW);

    let signin = handle_embed_home(&config, &store, None);
    assert_eq!(signin.status, 200);
    assert!(signin.body.contains("#0B0F14"));
    assert!(signin.body.contains("#E9D28A"));
    assert!(signin.body.contains("<em>fully</em>"));
    assert!(signin.body.contains("$2.4B"));
    assert!(signin.body.contains("98k"));
    assert!(signin.body.contains("4.9"));
    assert!(signin.body.contains("versa-bars"));
    assert!(signin.body.contains("/api/embed/sign-in-methods"));
    assert!(signin.body.contains("/api/embed/tx"));
    assert!(signin.body.contains("Continue with passkey"));
    assert!(signin.body.contains("Need access? Ask your workspace admin for an invite."));
    assert!(!signin.body.to_ascii_lowercase().contains("sign up"));
    assert_no_emoji(&signin.body);
    assert_no_external_cdn(&signin.body);

    let admin_tok = issuer.access_token("u-owner", "owner@two.test", TENANT_ID, &[]);
    let admin_claims =
        authenticate_api_token(&config, &issuer.jwks_json, Some(&admin_tok), FIXED_NOW)
            .expect("admin claims");
    let workspace = handle_embed_home(&config, &store, Some(&admin_claims));
    assert_eq!(workspace.status, 200);
    assert!(workspace.body.contains("TenantApp Two Workspace"));
    assert!(workspace.body.contains("Northwind Treasury"));
    assert!(workspace.body.contains("versa-finance-vault"));
    assert!(workspace.body.contains("Open Local Admin Panel"));
    assert_no_emoji(&workspace.body);
    assert_no_external_cdn(&workspace.body);

    let admin_url = Url::parse(&format!("{APP_URL}/admin")).expect("url");
    let admin_page =
        dispatch_public_route(&config, "GET", "/admin", &admin_url, &[], &ctx).expect("admin page");
    assert_eq!(admin_page.status, 200);
    assert!(admin_page.body.contains("App Vault"));
    assert!(admin_page.body.contains("/api/local-admin/vault"));
    assert!(admin_page.body.contains("versa-finance-vault"));
    assert_no_emoji(&admin_page.body);
    assert_no_external_cdn(&admin_page.body);
}
