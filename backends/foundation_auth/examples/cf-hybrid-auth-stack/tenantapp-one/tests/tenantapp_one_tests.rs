//! Native Rust acceptance and unit tests for TenantApp One.
//!
//! Tests run against the public crate API with deterministic clocks and
//! seeded entropy so no test relies on global wall clocks, global RNGs, or
//! network access.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine as _;
use cf_hybrid_tenantapp_one::app::{
    authenticate_api_token, dispatch_api_route, dispatch_public_route, extract_cookie,
    finalize_callback, handle_home, prepare_callback,
};
use cf_hybrid_tenantapp_one::config::{sanitize_return_to, AppConfig};
use cf_hybrid_tenantapp_one::local_authz::{LocalAuthzStore, PrincipalIdentity};
use cf_hybrid_tenantapp_one::oidc::{
    build_authorize_url, build_token_exchange_body, pkce_s256, sign_tx_cookie,
    verify_callback_state, verify_tx_cookie, PendingOidcTx, TokenExchangeResponse, OIDC_TX_COOKIE,
    SESSION_COOKIE,
};
use ed25519_compact::{KeyPair, Seed};
use foundation_context::{Clock, Ctx, MonotonicClock};
use serde_json::{json, Value};
use url::Url;

const ISSUER: &str = "https://auth.example.test";
const APP_URL: &str = "https://one.tenant.test";
const CLIENT_ID: &str = "tenantapp-one-client";
const TENANT_ID: &str = "tenant-one";
const STATE_SECRET: &str = "tenantapp-one-state-secret-32-bytes";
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
    Ctx::with_seed(clock, 0x51A7_E001)
}

fn test_config(extra: &[(&str, &str)]) -> AppConfig {
    let mut vars: HashMap<&str, &str> = HashMap::from([
        ("AUTH_ISSUER_URL", ISSUER),
        ("APP_BASE_URL", APP_URL),
        ("OIDC_CLIENT_ID", CLIENT_ID),
        ("TENANT_ID", TENANT_ID),
        ("TENANT_NAME", "TenantApp One"),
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

fn tx_cookie_from_set_cookie(set_cookie: &str) -> String {
    set_cookie
        .split(';')
        .next()
        .expect("cookie pair")
        .to_string()
}

#[test]
fn config_fails_closed_when_required_values_missing() {
    let req_url = Url::parse("https://one.tenant.test/").expect("url");
    let err = AppConfig::load_with(&req_url, |name| match name {
        "AUTH_ISSUER_URL" => Some(ISSUER.to_string()),
        "OIDC_CLIENT_ID" => Some(CLIENT_ID.to_string()),
        "TENANT_ID" => Some(TENANT_ID.to_string()),
        _ => None,
    })
    .expect_err("missing APP_STATE_SECRET must fail closed");
    assert!(err.contains("APP_STATE_SECRET"));
}

#[test]
fn sanitize_return_to_blocks_open_redirects() {
    assert_eq!(sanitize_return_to(Some("/admin")), "/admin");
    assert_eq!(sanitize_return_to(Some("/api/tenant/data?x=1")), "/api/tenant/data?x=1");
    assert_eq!(sanitize_return_to(Some("https://evil.test")), "/");
    assert_eq!(sanitize_return_to(Some("//evil.test")), "/");
    assert_eq!(sanitize_return_to(Some("/\\evil")), "/");
    assert_eq!(sanitize_return_to(None), "/");
}

#[test]
fn login_redirect_sets_pkce_and_signed_tx_cookie() {
    let config = test_config(&[]);
    let ctx = test_ctx(FIXED_NOW);
    let url = Url::parse(&format!("{APP_URL}/login?return_to=/admin")).expect("url");
    let resp = dispatch_public_route(&config, "GET", "/login", &url, &ctx).expect("login handled");
    assert_eq!(resp.status, 302);
    let location = resp.header("Location").expect("location header");
    let authorize = Url::parse(location).expect("valid authorize url");
    assert_eq!(authorize.path(), "/oauth/authorize");
    let params: HashMap<String, String> = authorize.query_pairs().into_owned().collect();
    assert_eq!(params.get("response_type").map(String::as_str), Some("code"));
    assert_eq!(params.get("client_id").map(String::as_str), Some(CLIENT_ID));
    assert_eq!(params.get("tenant_id").map(String::as_str), Some(TENANT_ID));
    assert_eq!(
        params.get("code_challenge_method").map(String::as_str),
        Some("S256")
    );
    assert_eq!(
        params.get("redirect_uri").map(String::as_str),
        Some("https://one.tenant.test/callback")
    );

    let set_cookie = resp.header("Set-Cookie").expect("set-cookie header");
    assert!(set_cookie.contains(&format!("{OIDC_TX_COOKIE}=")));
    assert!(set_cookie.contains("HttpOnly"));
    assert!(set_cookie.contains("SameSite=Lax"));
    assert!(set_cookie.contains("; Secure"));

    let cookie_pair = tx_cookie_from_set_cookie(set_cookie);
    let raw_value = extract_cookie(Some(&cookie_pair), OIDC_TX_COOKIE).expect("tx value");
    let tx = verify_tx_cookie(&raw_value, STATE_SECRET, FIXED_NOW).expect("valid tx cookie");
    assert_eq!(tx.return_to, "/admin");
    assert_eq!(
        params.get("code_challenge").map(String::as_str),
        Some(pkce_s256(&tx.code_verifier).as_str())
    );
    assert!(verify_callback_state(&tx, params.get("state").expect("state")).is_ok());
    assert!(verify_callback_state(&tx, "tampered-state").is_err());
    assert!(verify_tx_cookie(&raw_value, STATE_SECRET, FIXED_NOW + 301).is_err());
    assert!(verify_tx_cookie(&format!("{raw_value}x"), STATE_SECRET, FIXED_NOW).is_err());

    let auth_url = build_authorize_url(&config, &tx);
    assert!(auth_url.starts_with(&format!("{ISSUER}/oauth/authorize?")));
    let body = build_token_exchange_body(&config, "code-123", &tx.code_verifier);
    assert!(body.contains("grant_type=authorization_code"));
    assert!(body.contains("code=code-123"));
}

#[test]
fn callback_verifies_jwks_nonce_token_use_and_sets_session_cookie() {
    let config = test_config(&[("LOCAL_ADMIN_EMAILS", "owner@one.test")]);
    let store = LocalAuthzStore::from_config(&config).expect("store");
    let issuer = TestIssuer::new(7);
    let tx = PendingOidcTx {
        state: "state-ok".to_string(),
        code_verifier: "verifier-secret".to_string(),
        nonce: "nonce-ok".to_string(),
        return_to: "/admin".to_string(),
        exp: FIXED_NOW + 300,
    };
    let signed = sign_tx_cookie(&tx, STATE_SECRET).expect("signed tx");
    let cb_url = Url::parse(&format!("{APP_URL}/callback?code=abc&state=state-ok")).expect("url");
    let cookie_hdr = format!("{OIDC_TX_COOKIE}={signed}");
    let (code, verified_tx) =
        prepare_callback(&config, &cb_url, Some(&cookie_hdr), FIXED_NOW).expect("valid callback");
    assert_eq!(code, "abc");

    let tokens = TokenExchangeResponse {
        access_token: issuer.access_token("u-owner", "owner@one.test", TENANT_ID, &["tenant_owner"]),
        id_token: issuer.id_token("u-owner", "owner@one.test", TENANT_ID, "nonce-ok"),
        token_type: "Bearer".to_string(),
        expires_in: 900,
        scope: "openid profile email".to_string(),
    };
    let resp = finalize_callback(
        &config,
        &store,
        &issuer.jwks_json,
        &tokens,
        &verified_tx,
        Some("application/json"),
        FIXED_NOW,
    );
    assert_eq!(resp.status, 200);
    let data = resp.json().expect("json");
    assert_eq!(data["authenticated"], true);
    assert_eq!(data["tenant_id"], TENANT_ID);
    assert_eq!(data["local_roles"], json!(["app_admin"]));
    let cookies = resp.headers_named("Set-Cookie");
    assert!(cookies.iter().any(|c| c.contains("Max-Age=0")));
    assert!(cookies.iter().any(|c| c.contains(&format!("{SESSION_COOKIE}="))));

    // Browser navigation redirects to sanitized return_to.
    let html_resp = finalize_callback(
        &config,
        &store,
        &issuer.jwks_json,
        &tokens,
        &verified_tx,
        Some("text/html,application/xhtml+xml"),
        FIXED_NOW,
    );
    assert_eq!(html_resp.status, 302);
    assert_eq!(html_resp.header("Location"), Some("/admin"));

    // Nonce mismatch fails closed with 401.
    let bad_nonce_tokens = TokenExchangeResponse {
        id_token: issuer.id_token("u-owner", "owner@one.test", TENANT_ID, "wrong-nonce"),
        ..tokens
    };
    let bad_resp = finalize_callback(
        &config,
        &store,
        &issuer.jwks_json,
        &bad_nonce_tokens,
        &verified_tx,
        Some("application/json"),
        FIXED_NOW,
    );
    assert_eq!(bad_resp.status, 401);
    assert_eq!(bad_resp.json().expect("json")["error"], "invalid_nonce");
}

#[test]
fn global_auth_core_roles_never_grant_local_access_and_cross_tenant_is_blocked() {
    let config = test_config(&[("LOCAL_ADMIN_EMAILS", "admin@one.test")]);
    let mut store = LocalAuthzStore::from_config(&config).expect("store");
    let issuer = TestIssuer::new(11);

    // SuperAdmin from Auth Core without local grant gets 403 on local endpoints.
    let super_admin_tok = issuer.access_token(
        "u-global",
        "global@authcore.test",
        TENANT_ID,
        &["platform_super_admin", "tenant_owner"],
    );
    let super_claims =
        authenticate_api_token(&config, &issuer.jwks_json, Some(&super_admin_tok), FIXED_NOW)
            .expect("valid auth core jwt");
    for path in [
        "/api/tenant/data",
        "/api/local-admin/roles",
        "/api/local-admin/members",
        "/api/local-admin/resources",
    ] {
        let resp = dispatch_api_route(&config, &mut store, "GET", path, &[], &super_claims);
        assert_eq!(resp.status, 403, "expected 403 on {path}");
    }

    // Presenting an id_token instead of access_token returns 401.
    let id_tok = issuer.id_token("u-admin", "admin@one.test", TENANT_ID, "n1");
    let id_err = authenticate_api_token(&config, &issuer.jwks_json, Some(&id_tok), FIXED_NOW)
        .expect_err("id_token must be rejected");
    assert_eq!(id_err.status, 401);

    // Wrong tenant token is rejected with 403 even when email matches LOCAL_ADMIN_EMAILS.
    let other_tenant_tok =
        issuer.access_token("u-admin", "admin@one.test", "tenant-two", &["tenant_owner"]);
    let tenant_err =
        authenticate_api_token(&config, &issuer.jwks_json, Some(&other_tenant_tok), FIXED_NOW)
            .expect_err("cross-tenant token must fail closed");
    assert_eq!(tenant_err.status, 403);
}

#[test]
fn local_admin_panel_crud_and_scoped_resources_work() {
    let config = test_config(&[("LOCAL_ADMIN_EMAILS", "admin@one.test")]);
    let mut store = LocalAuthzStore::from_config(&config).expect("store");
    let issuer = TestIssuer::new(23);

    let admin_tok = issuer.access_token("u-admin", "admin@one.test", TENANT_ID, &[]);
    let admin_claims =
        authenticate_api_token(&config, &issuer.jwks_json, Some(&admin_tok), FIXED_NOW)
            .expect("admin claims");

    // Create custom role.
    let role_body = json!({
        "id": "ops_reader",
        "name": "Operations Reader",
        "description": "Reads workspace records",
        "permissions": ["resources:read", "workspace:read"]
    })
    .to_string();
    let r = dispatch_api_route(
        &config,
        &mut store,
        "POST",
        "/api/local-admin/roles",
        role_body.as_bytes(),
        &admin_claims,
    );
    assert_eq!(r.status, 200);

    // Reject unknown permission.
    let bad_role = json!({
        "id": "bad_role",
        "name": "Bad",
        "permissions": ["platform:destroy"]
    })
    .to_string();
    assert_eq!(
        dispatch_api_route(
            &config,
            &mut store,
            "POST",
            "/api/local-admin/roles",
            bad_role.as_bytes(),
            &admin_claims,
        )
        .status,
        400
    );

    // Assign member to custom role.
    let member_body = json!({
        "id": "mbr-alice",
        "email": "alice@one.test",
        "roles": ["ops_reader"]
    })
    .to_string();
    let m = dispatch_api_route(
        &config,
        &mut store,
        "POST",
        "/api/local-admin/members",
        member_body.as_bytes(),
        &admin_claims,
    );
    assert_eq!(m.status, 200);

    // Cannot delete role still assigned to member or reserved app_admin.
    assert_eq!(
        dispatch_api_route(
            &config,
            &mut store,
            "DELETE",
            "/api/local-admin/roles/ops_reader",
            &[],
            &admin_claims,
        )
        .status,
        409
    );
    assert_eq!(
        dispatch_api_route(
            &config,
            &mut store,
            "DELETE",
            "/api/local-admin/roles/app_admin",
            &[],
            &admin_claims,
        )
        .status,
        409
    );

    // Alice can read workspace resources she is permitted to see, not restricted billing.
    let alice_tok = issuer.access_token("u-alice", "alice@one.test", TENANT_ID, &[]);
    let alice_claims =
        authenticate_api_token(&config, &issuer.jwks_json, Some(&alice_tok), FIXED_NOW)
            .expect("alice claims");
    let alice_res = dispatch_api_route(
        &config,
        &mut store,
        "GET",
        "/api/local-admin/resources",
        &[],
        &alice_claims,
    );
    assert_eq!(alice_res.status, 200);
    let ids: Vec<String> = alice_res.json().expect("json")["resources"]
        .as_array()
        .expect("array")
        .iter()
        .map(|item| item["id"].as_str().expect("id").to_string())
        .collect();
    assert_eq!(ids, vec!["res-roadmap".to_string()]);

    // Alice cannot mutate roles, members, or resources.
    assert_eq!(
        dispatch_api_route(
            &config,
            &mut store,
            "POST",
            "/api/local-admin/resources",
            b"{}",
            &alice_claims,
        )
        .status,
        403
    );

    // Disabling bootstrap admin fails closed because they are the last active app_admin.
    let disable_last = json!({
        "id": "mbr-admin",
        "email": "admin@one.test",
        "roles": ["viewer"],
        "status": "active"
    })
    .to_string();
    assert_eq!(
        dispatch_api_route(
            &config,
            &mut store,
            "POST",
            "/api/local-admin/members",
            disable_last.as_bytes(),
            &admin_claims,
        )
        .status,
        409
    );

    // Verify local resource creation and removal.
    let create_res = json!({
        "id": "res-runbook",
        "name": "Ops Runbook",
        "kind": "document",
        "required_permission": "workspace:read",
        "classification": "internal"
    })
    .to_string();
    assert_eq!(
        dispatch_api_route(
            &config,
            &mut store,
            "POST",
            "/api/local-admin/resources",
            create_res.as_bytes(),
            &admin_claims,
        )
        .status,
        200
    );
    assert_eq!(
        dispatch_api_route(
            &config,
            &mut store,
            "DELETE",
            "/api/local-admin/resources/res-runbook",
            &[],
            &admin_claims,
        )
        .status,
        200
    );

    // Remove Alice then delete custom role cleanly.
    assert_eq!(
        dispatch_api_route(
            &config,
            &mut store,
            "DELETE",
            "/api/local-admin/members/mbr-alice",
            &[],
            &admin_claims,
        )
        .status,
        200
    );
    assert_eq!(
        dispatch_api_route(
            &config,
            &mut store,
            "DELETE",
            "/api/local-admin/roles/ops_reader",
            &[],
            &admin_claims,
        )
        .status,
        200
    );

    // Verify home page HTML and CSP security headers.
    let home = handle_home(&config, &store, Some(&admin_claims));
    assert_eq!(home.status, 200);
    assert!(home.body.contains("TenantApp One Workspace"));
    assert!(home.body.contains("Open Local Admin Panel"));
    assert!(home
        .header("Content-Security-Policy")
        .expect("csp")
        .contains("frame-ancestors 'none'"));
    assert_eq!(home.header("X-Content-Type-Options"), Some("nosniff"));

    // Verify public health and admin routes.
    let ctx = test_ctx(FIXED_NOW);
    let health = dispatch_public_route(
        &config,
        "GET",
        "/health",
        &Url::parse(&format!("{APP_URL}/health")).expect("url"),
        &ctx,
    )
    .expect("health");
    assert_eq!(health.status, 200);
    assert_eq!(health.json().expect("json")["app"], "tenantapp-one");
    assert_eq!(health.json().expect("json")["auth_mode"], "redirect");

    let admin_page = dispatch_public_route(
        &config,
        "GET",
        "/admin",
        &Url::parse(&format!("{APP_URL}/admin")).expect("url"),
        &ctx,
    )
    .expect("admin page");
    assert_eq!(admin_page.status, 200);
    assert!(admin_page.body.contains("Local Admin Panel"));

    // Ensure resolve_member honors explicit member disablement over bootstrap email.
    let mut store_with_two_admins = LocalAuthzStore::from_config(&test_config(&[
        ("LOCAL_ADMIN_EMAILS", "admin@one.test,backup@one.test"),
    ]))
    .expect("store");
    store_with_two_admins
        .upsert_member(cf_hybrid_tenantapp_one::local_authz::UpsertMemberRequest {
            id: Some("mbr-admin-disabled".to_string()),
            subject: Some("u-admin".to_string()),
            email: Some("admin@one.test".to_string()),
            roles: vec!["viewer".to_string()],
            status: cf_hybrid_tenantapp_one::local_authz::MemberStatus::Disabled,
        })
        .expect("disable one admin when backup exists");
    assert!(store_with_two_admins
        .resolve_member(&PrincipalIdentity {
            subject: "u-admin".to_string(),
            email: Some("admin@one.test".to_string()),
        })
        .is_none());
}
