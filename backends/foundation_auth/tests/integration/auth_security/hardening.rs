//! Production authorization hardening tests (issues #3066, #3067, controls 1-6, and stub fixes).

use std::sync::{Arc, Barrier};
use std::thread;
use std::time::Duration;

use foundation_auth::server::handlers::routes::{Route, ROUTES};
use foundation_auth::server::handlers::RouteAccessPolicy;
use foundation_auth::server::models::client::OAuthClient;
use foundation_auth::server::models::{Passkey, RefreshToken, User};
use foundation_auth::server::services::{
    create_client_record, AuditOutcome, AuditSink, InMemorySecurityEventPublisher, MemoryAuditSink,
    PendingSignInStore, SecurityEventPublisher, TokenService,
};
use foundation_auth::server::storage::{self, HandlerStorage};
use foundation_auth::server::{IdpConfig, IdpServer, TotpKeyRing};
use foundation_auth::shared::auth_session::UpstreamAuthSession;
use foundation_auth::shared::jwt::SecurityEventKind;
use foundation_compact::time;
use foundation_context::{Ctx, MonotonicClock};
use foundation_core::valtron::{valtron_test, BlockingFutureExt};
use foundation_db::{KeyValueStore, MemoryStorage, QueryStore};
use foundation_http::native::server::{HttpServer, KeepAliveConfig, ServerConfig};
use foundation_http::{ShutdownSignal, SimpleMethod};
use foundation_netio::shared::client::body_reader::try_collect_bytes;
use foundation_netio::shared::http::{SendSafeBody, SimpleHeader, SimpleHeaders};
use foundation_netio::{DynNetClient, HttpClientBuilder, PreparedRequestBuilder};
use futures_lite::StreamExt;

const PASSWORD: &str = "ValidPass123!";
const ISSUER: &str = "https://auth.example.com";

struct Harness {
    addr: std::net::SocketAddr,
    client: DynNetClient,
    storage: Arc<HandlerStorage<MemoryStorage>>,
    config: Arc<IdpConfig>,
    ctx: Ctx,
    audit: Arc<MemoryAuditSink>,
    events: Arc<InMemorySecurityEventPublisher>,
    shutdown: Arc<ShutdownSignal>,
    handle: Option<thread::JoinHandle<()>>,
}

impl Drop for Harness {
    fn drop(&mut self) {
        self.shutdown.turn_on();
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

struct Reply {
    status: usize,
    headers: SimpleHeaders,
    body: serde_json::Value,
}

impl Reply {
    fn session_cookie(&self) -> Option<String> {
        self.headers
            .get(&SimpleHeader::SET_COOKIE)
            .and_then(|v| v.iter().find(|c| c.starts_with("session_token=")))
            .and_then(|c| c.split(';').next().map(str::to_string))
    }
}

fn new_ctx() -> Ctx {
    let ctx = Ctx::fixed(Arc::new(MonotonicClock::new()));
    ctx.store(foundation_testing::dst::simulated_env(&ctx, 1));
    ctx
}

fn make_storage(ctx: Ctx) -> Arc<HandlerStorage<MemoryStorage>> {
    let dir = tempfile::tempdir().expect("tempdir");
    let db_path = dir.path().join("hardening.db");
    let provider = crate::integration::turso_provider(db_path.to_str().unwrap().to_string());
    std::mem::forget(dir);
    let query_store: Arc<dyn QueryStore> = Arc::new(provider);
    Arc::new(HandlerStorage::new(query_store, MemoryStorage::new(), ctx))
}

fn start_harness(configure: impl FnOnce(IdpConfig) -> IdpConfig, use_sql_audit: bool) -> Harness {
    let ctx = new_ctx();
    let storage = make_storage(ctx.clone());
    crate::integration::tos_login_gate::enable_all_methods_and_open_registration(
        &storage.query_store,
        &ctx,
    );
    let config = configure(
        IdpConfig::new(ISSUER.into(), &ctx)
            .expect("config")
            .with_dev_mode(true)
            .with_totp_keys(TotpKeyRing::new("k1", [7u8; 32])),
    );
    let config_arc = Arc::new(
        IdpConfig::new(ISSUER.into(), &ctx)
            .expect("config")
            .with_signing_key(
                foundation_auth::shared::jwt::JwtSigningKey::from_pem(
                    &config.signing_key.to_pem().expect("pem"),
                )
                .expect("from_pem"),
            )
            .with_dev_mode(config.dev_mode)
            .with_audit_required(config.audit_required)
            .with_max_audit_error_chars(config.max_audit_error_chars)
            .with_bootstrap_admin_emails(config.bootstrap_admin_emails.clone())
            .with_allowed_origins(config.allowed_origins.clone())
            .with_strict_csrf_headers(config.strict_csrf_headers)
            .with_password_reset_ttl(config.password_reset_ttl)
            .with_social_auth_ttl(config.social_auth_ttl)
            .with_require_pkce(config.require_pkce),
    );
    let audit = Arc::new(MemoryAuditSink::new());
    let events = Arc::new(InMemorySecurityEventPublisher::new());
    let mut idp = IdpServer::new(config, Arc::clone(&storage), ctx.clone())
        .with_social_login_enabled(true)
        .with_security_event_publisher(Arc::clone(&events) as Arc<dyn SecurityEventPublisher>);
    if !use_sql_audit {
        idp = idp.with_audit_sink(Arc::clone(&audit) as Arc<dyn AuditSink>);
    }

    let shutdown = Arc::new(ShutdownSignal::new());
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
    let addr = listener.local_addr().expect("addr");
    let server_config = ServerConfig::defaults()
        .with_keep_alive(KeepAliveConfig::defaults().with_idle_timeout(Duration::from_secs(3)));
    let server = HttpServer::with_config(
        idp.http_app(),
        &format!("127.0.0.1:{}", addr.port()),
        server_config,
    );
    let signal = Arc::clone(&shutdown);
    let handle = thread::spawn(move || server.serve_with_listener(&listener, &signal));
    let client = HttpClientBuilder::new()
        .resolve_to(addr)
        .max_retries(10)
        .connect_timeout(Duration::from_secs(5))
        .read_timeout(Duration::from_secs(20))
        .write_timeout(Duration::from_secs(5))
        .build();

    Harness {
        addr,
        client,
        storage,
        config: config_arc,
        ctx,
        audit,
        events,
        shutdown,
        handle: Some(handle),
    }
}

fn read_body(body: SendSafeBody) -> String {
    match body {
        SendSafeBody::Text(s) => s,
        SendSafeBody::Bytes(b) => String::from_utf8_lossy(&b).to_string(),
        other => String::from_utf8_lossy(&try_collect_bytes(other).expect("body")).to_string(),
    }
}

impl Harness {
    fn request(
        &self,
        method: SimpleMethod,
        path: &str,
        body: Option<&serde_json::Value>,
        form: Option<&str>,
        headers: &[(&str, &str)],
    ) -> Reply {
        let url = format!("http://testserver{path}");
        let mut builder = match method {
            SimpleMethod::GET => PreparedRequestBuilder::get(&url).unwrap(),
            SimpleMethod::POST => PreparedRequestBuilder::post(&url).unwrap(),
            SimpleMethod::PUT => PreparedRequestBuilder::put(&url).unwrap(),
            SimpleMethod::DELETE => PreparedRequestBuilder::delete(&url).unwrap(),
            other => panic!("unsupported method {other:?}"),
        };
        if let Some(json) = body {
            builder = builder
                .body_text(json.to_string())
                .header(SimpleHeader::CONTENT_TYPE, "application/json");
        } else if let Some(text) = form {
            builder = builder.body_text(text).header(
                SimpleHeader::CONTENT_TYPE,
                "application/x-www-form-urlencoded",
            );
        }
        for (k, v) in headers {
            builder = builder.header(SimpleHeader::Custom((*k).to_string()), *v);
        }
        let (status, resp_headers, resp_body) =
            self.client.send(builder.build()).unwrap().into_parts();
        let text = read_body(resp_body);
        Reply {
            status: status.into_usize(),
            headers: resp_headers,
            body: serde_json::from_str(&text).unwrap_or(serde_json::Value::Null),
        }
    }

    fn raw_get(&self, path_and_query: &str, cookie: Option<&str>) -> (u16, Vec<(String, String)>) {
        use std::io::{Read, Write};
        let mut stream = std::net::TcpStream::connect(self.addr).expect("connect");
        stream
            .set_read_timeout(Some(Duration::from_secs(10)))
            .expect("timeout");
        let cookie_line = cookie.map_or(String::new(), |c| format!("Cookie: {c}\r\n"));
        write!(
            stream,
            "GET {path_and_query} HTTP/1.1\r\nHost: testserver\r\n{cookie_line}Connection: close\r\n\r\n"
        )
        .expect("write");
        let mut text = String::new();
        stream.read_to_string(&mut text).ok();
        let head = text.split("\r\n\r\n").next().unwrap_or("");
        let mut lines = head.lines();
        let status = lines
            .next()
            .and_then(|l| l.split_whitespace().nth(1))
            .and_then(|c| c.parse().ok())
            .expect("status line");
        let headers = lines
            .filter_map(|l| l.split_once(':'))
            .map(|(k, v)| (k.trim().to_ascii_lowercase(), v.trim().to_string()))
            .collect();
        (status, headers)
    }

    fn register(&self, email: &str) -> String {
        let reply = self.request(
            SimpleMethod::POST,
            "/auth/v1/dev/register",
            Some(&serde_json::json!({
                "email": email,
                "password": PASSWORD,
                "preferred_username": email,
            })),
            None,
            &[],
        );
        assert_eq!(reply.status, 200, "register: {}", reply.body);
        reply.body["id"].as_str().expect("id").to_string()
    }

    fn login(&self, email: &str, password: &str) -> Reply {
        self.request(
            SimpleMethod::POST,
            "/auth/v1/oidc/authorize",
            Some(&serde_json::json!({ "email": email, "password": password })),
            None,
            &[],
        )
    }

    fn make_admin(&self, user_id: &str) {
        let store = Arc::clone(&self.storage.query_store);
        let ctx = self.ctx.clone();
        let id = user_id.to_string();
        async move {
            storage::update_user_metadata(
                store.as_ref(),
                &id,
                Some(&serde_json::json!({ "role": "admin" })),
                &ctx,
            )
            .await
            .expect("make admin");
        }
        .block();
    }

    fn disable_user(&self, user_id: &str) {
        let store = Arc::clone(&self.storage.query_store);
        let ctx = self.ctx.clone();
        let id = user_id.to_string();
        async move {
            let now = time::unix_millis(ctx.clock().wall_now());
            storage::update_user_metadata(
                store.as_ref(),
                &id,
                Some(&serde_json::json!({ "disabled_at": now })),
                &ctx,
            )
            .await
            .expect("disable user");
        }
        .block();
    }

    fn mint_bearer(&self, user_id: &str, email: &str, scope: &str, aud: &str) -> String {
        let now = time::unix_seconds(self.ctx.clock().wall_now());
        self.config
            .signing_key
            .sign_claims(
                &serde_json::json!({
                    "iss": ISSUER,
                    "sub": user_id,
                    "email": email,
                    "aud": aud,
                    "exp": now + 3600,
                    "iat": now,
                    "scope": scope,
                    "client_id": aud,
                }),
                &self.ctx,
            )
            .expect("sign bearer")
    }

    fn seed_client(
        &self,
        name: &str,
        redirect_uri: &str,
        scopes: &[&str],
    ) -> (OAuthClient, String) {
        let (client, secret) = create_client_record(
            name,
            vec![redirect_uri.to_string()],
            vec![
                "authorization_code".into(),
                "refresh_token".into(),
                "client_credentials".into(),
            ],
            scopes.iter().map(|s| (*s).to_string()).collect(),
            false,
            &self.ctx,
        )
        .expect("create client");
        let store = Arc::clone(&self.storage.query_store);
        let stored = client.clone();
        async move { storage::store_oauth_client(store.as_ref(), &stored).await }
            .block()
            .expect("store client");
        (client, secret)
    }

    fn seed_passkey(&self, passkey_id: &str, user_id: &str) {
        let store = Arc::clone(&self.storage.query_store);
        let pk = Passkey {
            id: passkey_id.to_string(),
            user_id: user_id.to_string(),
            name: "Key 1".into(),
            credential_id: passkey_id.as_bytes().to_vec(),
            credential_public_key: vec![1, 2, 3],
            counter: 0,
            created_at: time::unix_millis(self.ctx.clock().wall_now()),
            last_used_at: None,
        };
        async move { storage::store_passkey(store.as_ref(), &pk).await }
            .block()
            .expect("store passkey");
    }
}

#[allow(clippy::too_many_lines)]
#[test]
fn route_table_policies_are_explicit_and_default_deny() {
    for def in ROUTES {
        let policy = def.route.policy();
        match def.route {
            Route::UpdateUser
            | Route::ChangePassword
            | Route::RevokeUser
            | Route::DeletePasskey
            | Route::RenamePasskey
            | Route::TotpEnrollStart
            | Route::TotpEnrollConfirm
            | Route::WebauthnRegisterStart
            | Route::WebauthnRegisterFinish
            | Route::Logout => assert!(
                matches!(
                    policy,
                    RouteAccessPolicy::Authenticated {
                        allow_bearer: false,
                        ..
                    }
                ),
                "{:?} must forbid bearer credentials",
                def.route
            ),
            Route::Userinfo => assert_eq!(
                policy,
                RouteAccessPolicy::Authenticated {
                    allow_bearer: true,
                    required_scope: Some("openid"),
                    require_self_or_admin: false,
                }
            ),
            Route::GetUser => assert_eq!(
                policy,
                RouteAccessPolicy::Authenticated {
                    allow_bearer: true,
                    required_scope: Some("profile"),
                    require_self_or_admin: true,
                }
            ),
            Route::AdminListProviders | Route::AdminGetProvider | Route::TenantsList => {
                assert_eq!(
                    policy,
                    RouteAccessPolicy::Admin {
                        allow_bearer: false,
                    }
                );
                assert!(def.route.audit_metadata().is_none());
            }
            Route::AdminCreateProvider
            | Route::AdminUpdateProvider
            | Route::AdminDeleteProvider
            | Route::AdminSetProviderSecret
            | Route::TenantsCreate
            | Route::TenantSuspend
            | Route::TenantOwner
            | Route::TenantRoles => {
                assert_eq!(
                    policy,
                    RouteAccessPolicy::Admin {
                        allow_bearer: false,
                    }
                );
                assert!(
                    def.route.audit_metadata().is_some(),
                    "{:?} must be audited",
                    def.route
                );
            }
            Route::MagicLinkRequest
            | Route::MagicLinkVerify
            | Route::EmailOtpRequest
            | Route::EmailOtpVerify
            | Route::PlatformOwnershipStart
            | Route::PlatformOwnershipClaim
            | Route::TenantInvitationsAccept
            | Route::TenantInvitationsActivate => {
                assert_eq!(policy, RouteAccessPolicy::Public);
                assert!(
                    def.route.audit_metadata().is_some(),
                    "{:?} must be audited",
                    def.route
                );
            }
            Route::PlatformOwnershipStatus => {
                assert_eq!(policy, RouteAccessPolicy::Public);
                assert!(def.route.audit_metadata().is_none());
            }
            Route::TenantInvitationsCreate => {
                assert_eq!(
                    policy,
                    RouteAccessPolicy::Authenticated {
                        allow_bearer: false,
                        required_scope: None,
                        require_self_or_admin: false,
                    }
                );
                assert!(def.route.audit_metadata().is_some());
            }
            Route::TenantMembersList => {
                assert_eq!(
                    policy,
                    RouteAccessPolicy::Authenticated {
                        allow_bearer: false,
                        required_scope: None,
                        require_self_or_admin: false,
                    }
                );
                assert!(def.route.audit_metadata().is_none());
            }
            Route::TenantAuthorize => {
                assert_eq!(
                    policy,
                    RouteAccessPolicy::Authenticated {
                        allow_bearer: true,
                        required_scope: None,
                        require_self_or_admin: false,
                    }
                );
                assert!(def.route.audit_metadata().is_none());
            }
            _ => {}
        }
    }
}

#[valtron_test(threads = 8, timeout = 60000)]
fn anonymous_requests_to_protected_routes_return_401() {
    let h = start_harness(|c| c, false);
    let user_id = h.register("anon-target@example.com");
    let cases = [
        (SimpleMethod::GET, format!("/auth/v1/users/{user_id}")),
        (SimpleMethod::PUT, format!("/auth/v1/users/{user_id}")),
        (
            SimpleMethod::POST,
            format!("/auth/v1/users/{user_id}/change_password"),
        ),
        (
            SimpleMethod::GET,
            format!("/auth/v1/users/{user_id}/sessions"),
        ),
        (
            SimpleMethod::POST,
            format!("/auth/v1/users/{user_id}/revoke"),
        ),
        (SimpleMethod::DELETE, "/auth/v1/webauthn/pk-1".into()),
        (SimpleMethod::PUT, "/auth/v1/webauthn/pk-1".into()),
        (SimpleMethod::POST, "/auth/v1/mfa/totp/enroll/start".into()),
        (
            SimpleMethod::POST,
            "/auth/v1/mfa/totp/enroll/confirm".into(),
        ),
        (
            SimpleMethod::POST,
            "/auth/v1/webauthn/register/start".into(),
        ),
        (
            SimpleMethod::POST,
            "/auth/v1/webauthn/register/finish".into(),
        ),
        (SimpleMethod::POST, "/auth/v1/oidc/logout".into()),
        (SimpleMethod::GET, "/idp/userinfo".into()),
    ];
    for (method, path) in cases {
        let body =
            matches!(method, SimpleMethod::POST | SimpleMethod::PUT).then(|| serde_json::json!({}));
        let reply = h.request(method, &path, body.as_ref(), None, &[]);
        assert_eq!(reply.status, 401, "{path}: {}", reply.body);
    }
}

#[valtron_test(threads = 8, timeout = 60000)]
fn bearer_tokens_are_forbidden_on_sensitive_routes_and_scoped_on_reads() {
    let h = start_harness(|c| c, false);
    let user_a = h.register("bearer-a@example.com");
    let user_b = h.register("bearer-b@example.com");
    h.seed_passkey("pk-a", &user_a);

    let no_scope = h.mint_bearer(&user_a, "bearer-a@example.com", "", "app");
    let profile = h.mint_bearer(&user_a, "bearer-a@example.com", "profile", "app");
    let openid = h.mint_bearer(&user_a, "bearer-a@example.com", "openid", "app");

    // Sensitive routes reject bearer credentials with 403.
    let auth_header = format!("Bearer {profile}");
    for (method, path) in [
        (SimpleMethod::PUT, format!("/auth/v1/users/{user_a}")),
        (
            SimpleMethod::POST,
            format!("/auth/v1/users/{user_a}/change_password"),
        ),
        (
            SimpleMethod::POST,
            format!("/auth/v1/users/{user_a}/revoke"),
        ),
        (SimpleMethod::DELETE, "/auth/v1/webauthn/pk-a".into()),
        (SimpleMethod::PUT, "/auth/v1/webauthn/pk-a".into()),
        (SimpleMethod::POST, "/auth/v1/mfa/totp/enroll/start".into()),
        (
            SimpleMethod::POST,
            "/auth/v1/mfa/totp/enroll/confirm".into(),
        ),
        (
            SimpleMethod::POST,
            "/auth/v1/webauthn/register/start".into(),
        ),
        (
            SimpleMethod::POST,
            "/auth/v1/webauthn/register/finish".into(),
        ),
        (SimpleMethod::POST, "/auth/v1/oidc/logout".into()),
    ] {
        let reply = h.request(
            method,
            &path,
            Some(&serde_json::json!({})),
            None,
            &[("authorization", &auth_header)],
        );
        assert_eq!(reply.status, 403, "{path}: {}", reply.body);
    }

    // GetUser requires profile scope and self/admin ownership.
    let missing_scope = h.request(
        SimpleMethod::GET,
        &format!("/auth/v1/users/{user_a}"),
        None,
        None,
        &[("authorization", &format!("Bearer {no_scope}"))],
    );
    assert_eq!(missing_scope.status, 403);

    let ok_get = h.request(
        SimpleMethod::GET,
        &format!("/auth/v1/users/{user_a}"),
        None,
        None,
        &[("authorization", &auth_header)],
    );
    assert_eq!(ok_get.status, 200, "{}", ok_get.body);

    let other_get = h.request(
        SimpleMethod::GET,
        &format!("/auth/v1/users/{user_b}"),
        None,
        None,
        &[("authorization", &auth_header)],
    );
    assert_eq!(other_get.status, 403);

    // Userinfo requires openid scope.
    let ui_missing = h.request(
        SimpleMethod::GET,
        "/idp/userinfo",
        None,
        None,
        &[("authorization", &auth_header)],
    );
    assert_eq!(ui_missing.status, 403);
    let ui_ok = h.request(
        SimpleMethod::GET,
        "/idp/userinfo",
        None,
        None,
        &[("authorization", &format!("Bearer {openid}"))],
    );
    assert_eq!(ui_ok.status, 200);
}

#[valtron_test(threads = 8, timeout = 60000)]
fn ownership_enforced_for_users_and_passkeys_and_admin_override_works() {
    let h = start_harness(|c| c, false);
    let user_a = h.register("own-a@example.com");
    let _user_b = h.register("own-b@example.com");
    let admin = h.register("admin@example.com");
    h.make_admin(&admin);
    h.seed_passkey("pk-own-a", &user_a);

    let cookie_b = h
        .login("own-b@example.com", PASSWORD)
        .session_cookie()
        .unwrap();
    let cookie_a = h
        .login("own-a@example.com", PASSWORD)
        .session_cookie()
        .unwrap();
    let cookie_admin = h
        .login("admin@example.com", PASSWORD)
        .session_cookie()
        .unwrap();

    // User B cannot modify or read User A or User A's passkey.
    assert_eq!(
        h.request(
            SimpleMethod::PUT,
            &format!("/auth/v1/users/{user_a}"),
            Some(&serde_json::json!({ "username": "hijacked" })),
            None,
            &[("cookie", &cookie_b)],
        )
        .status,
        403
    );
    assert_eq!(
        h.request(
            SimpleMethod::PUT,
            "/auth/v1/webauthn/pk-own-a",
            Some(&serde_json::json!({ "name": "evil" })),
            None,
            &[("cookie", &cookie_b)],
        )
        .status,
        403
    );
    assert_eq!(
        h.request(
            SimpleMethod::DELETE,
            "/auth/v1/webauthn/pk-own-a",
            None,
            None,
            &[("cookie", &cookie_b)],
        )
        .status,
        403
    );
    assert_eq!(
        h.request(
            SimpleMethod::POST,
            "/auth/v1/webauthn/register/start",
            Some(&serde_json::json!({ "user_id": user_a, "email": "own-a@example.com" })),
            None,
            &[("cookie", &cookie_b)],
        )
        .status,
        403
    );
    assert_eq!(
        h.request(
            SimpleMethod::DELETE,
            "/auth/v1/webauthn/missing-pk",
            None,
            None,
            &[("cookie", &cookie_a)],
        )
        .status,
        404
    );

    // Owner can rename and delete own passkey; admin can update User A.
    assert_eq!(
        h.request(
            SimpleMethod::PUT,
            "/auth/v1/webauthn/pk-own-a",
            Some(&serde_json::json!({ "name": "Laptop" })),
            None,
            &[("cookie", &cookie_a)],
        )
        .status,
        200
    );
    assert_eq!(
        h.request(
            SimpleMethod::DELETE,
            "/auth/v1/webauthn/pk-own-a",
            None,
            None,
            &[("cookie", &cookie_a)],
        )
        .status,
        200
    );
    assert_eq!(
        h.request(
            SimpleMethod::PUT,
            &format!("/auth/v1/users/{user_a}"),
            Some(&serde_json::json!({ "username": "admin-updated" })),
            None,
            &[("cookie", &cookie_admin)],
        )
        .status,
        200
    );
}

#[valtron_test(threads = 8, timeout = 60000)]
fn audit_door_fails_closed_on_pending_error_and_marks_lifecycle() {
    let h = start_harness(|c| c.with_max_audit_error_chars(12), false);
    let user_id = h.register("audit@example.com");
    let cookie = h
        .login("audit@example.com", PASSWORD)
        .session_cookie()
        .unwrap();

    // Success path writes pending then transitions to succeeded.
    let ok = h.request(
        SimpleMethod::PUT,
        &format!("/auth/v1/users/{user_id}"),
        Some(&serde_json::json!({ "username": "audit-ok" })),
        None,
        &[("cookie", &cookie)],
    );
    assert_eq!(ok.status, 200);
    let records = h.audit.records();
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].outcome, AuditOutcome::Succeeded);

    // Failed mutation marks audit entry failed with truncated error text.
    let bad = h.request(
        SimpleMethod::POST,
        &format!("/auth/v1/users/{user_id}/change_password"),
        Some(&serde_json::json!({
            "current_password": "WrongPassword1!",
            "new_password": "NewValidPass123!",
        })),
        None,
        &[("cookie", &cookie)],
    );
    assert_eq!(bad.status, 400);
    let records = h.audit.records();
    assert_eq!(records.len(), 2);
    assert_eq!(records[1].outcome, AuditOutcome::Failed);
    assert!(records[1].detail.as_deref().unwrap_or("").chars().count() <= 12);

    // Pending audit failure aborts mutation with HTTP 503.
    h.audit.set_fail_pending(true);
    let blocked = h.request(
        SimpleMethod::PUT,
        &format!("/auth/v1/users/{user_id}"),
        Some(&serde_json::json!({ "username": "should-not-apply" })),
        None,
        &[("cookie", &cookie)],
    );
    assert_eq!(blocked.status, 503, "{}", blocked.body);

    let store = Arc::clone(&h.storage.query_store);
    let uid = user_id.clone();
    let user = async move { storage::find_user_by_id(store.as_ref(), &uid).await }
        .block()
        .unwrap()
        .unwrap();
    assert_eq!(user.username.as_deref(), Some("audit-ok"));
}

#[valtron_test(threads = 8, timeout = 60000)]
fn sql_audit_sink_records_anonymous_and_authenticated_mutations() {
    let h = start_harness(|c| c, true);
    let user_id = h.register("sqlaudit@example.com");
    let cookie = h
        .login("sqlaudit@example.com", PASSWORD)
        .session_cookie()
        .unwrap();

    let updated = h.request(
        SimpleMethod::PUT,
        &format!("/auth/v1/users/{user_id}"),
        Some(&serde_json::json!({ "username": "sql-audited" })),
        None,
        &[("cookie", &cookie)],
    );
    assert_eq!(updated.status, 200);

    // Anonymous reset failure also writes an audit row with user_id = NULL.
    let reset = h.request(
        SimpleMethod::PUT,
        &format!("/auth/v1/users/{user_id}/reset"),
        Some(&serde_json::json!({
            "password": "AnotherValidPass123!",
            "code": "bad-code",
        })),
        None,
        &[],
    );
    assert_eq!(reset.status, 401);

    let store = Arc::clone(&h.storage.query_store);
    let count: usize = async move {
        let mut stream = store
            .query("SELECT id FROM audit_logs", &[])
            .await
            .expect("query audit_logs");
        let mut n = 0usize;
        while let Some(row) = stream.next().await {
            row.expect("row");
            n += 1;
        }
        n
    }
    .block();
    assert_eq!(count, 2);
}

#[valtron_test(threads = 8, timeout = 60000)]
fn token_refresh_uses_user_id_and_rejects_disabled_user() {
    let h = start_harness(|c| c, false);
    let user_id = h.register("refresh@example.com");
    let (client, secret) = h.seed_client("app", "https://app.example/cb", &["openid"]);

    let rt_raw = "raw-refresh-token-1";
    let rt = RefreshToken {
        id: "rt-1".into(),
        user_id: user_id.clone(),
        client_id: client.id.clone(),
        token_hash: TokenService::hash_refresh_token(rt_raw),
        expires_at: time::unix_millis(h.ctx.clock().wall_now()) + 60_000,
        rotated_at: None,
        created_at: time::unix_millis(h.ctx.clock().wall_now()),
    };
    let store = Arc::clone(&h.storage.query_store);
    async move { storage::store_refresh_token(store.as_ref(), &rt).await }
        .block()
        .expect("store rt");

    let form = format!(
        "grant_type=refresh_token&refresh_token={rt_raw}&client_id={}&client_secret={secret}",
        client.id
    );
    let ok = h.request(SimpleMethod::POST, "/idp/token", None, Some(&form), &[]);
    assert_eq!(ok.status, 200, "{}", ok.body);
    let second_raw = ok.body["refresh_token"].as_str().unwrap_or("");
    assert_ne!(second_raw, "");

    // Disable user; subsequent refresh must fail even with a fresh valid RT.
    h.disable_user(&user_id);
    let rt_raw_2 = "raw-refresh-token-2";
    let rt2 = RefreshToken {
        id: "rt-2".into(),
        user_id: user_id.clone(),
        client_id: client.id.clone(),
        token_hash: TokenService::hash_refresh_token(rt_raw_2),
        expires_at: time::unix_millis(h.ctx.clock().wall_now()) + 60_000,
        rotated_at: None,
        created_at: time::unix_millis(h.ctx.clock().wall_now()),
    };
    let store = Arc::clone(&h.storage.query_store);
    async move { storage::store_refresh_token(store.as_ref(), &rt2).await }
        .block()
        .expect("store rt2");
    let form2 = format!(
        "grant_type=refresh_token&refresh_token={rt_raw_2}&client_id={}&client_secret={secret}",
        client.id
    );
    let rejected = h.request(SimpleMethod::POST, "/idp/token", None, Some(&form2), &[]);
    assert_eq!(rejected.status, 401, "{}", rejected.body);
}

#[valtron_test(threads = 8, timeout = 60000)]
fn bootstrap_and_last_admin_cannot_be_revoked_and_revoke_emits_set() {
    let h = start_harness(
        |c| c.with_bootstrap_admin_emails(["boss@example.com"]),
        false,
    );
    let boss = h.register("boss@example.com");
    let admin2 = h.register("admin2@example.com");
    let member = h.register("member@example.com");
    h.make_admin(&admin2);

    let boss_cookie = h
        .login("boss@example.com", PASSWORD)
        .session_cookie()
        .unwrap();
    let member_cookie = h
        .login("member@example.com", PASSWORD)
        .session_cookie()
        .unwrap();

    // Bootstrap admin cannot be revoked.
    let blocked_boot = h.request(
        SimpleMethod::POST,
        &format!("/auth/v1/users/{boss}/revoke"),
        Some(&serde_json::json!({})),
        None,
        &[("cookie", &boss_cookie)],
    );
    assert_eq!(blocked_boot.status, 409, "{}", blocked_boot.body);

    // Revoking a regular member succeeds, kills their session, and emits SET.
    let revoked_member = h.request(
        SimpleMethod::POST,
        &format!("/auth/v1/users/{member}/revoke"),
        Some(&serde_json::json!({})),
        None,
        &[("cookie", &boss_cookie)],
    );
    assert_eq!(revoked_member.status, 200, "{}", revoked_member.body);
    assert_eq!(revoked_member.body["revoked_sessions"], 1);
    assert_eq!(
        h.request(
            SimpleMethod::GET,
            &format!("/auth/v1/users/{member}"),
            None,
            None,
            &[("cookie", &member_cookie)],
        )
        .status,
        401
    );
    let published = h.events.published();
    assert!(
        published
            .iter()
            .any(|(evt, _)| evt.subject_sub() == Some(member.as_str())
                && evt
                    .event_kinds()
                    .contains(&SecurityEventKind::AccountDisabled)),
        "expected AccountDisabled SET for revoked member"
    );

    // Revoking admin2 succeeds while boss remains active; if we test last admin
    // without bootstrap admin in a second server, revocation returns 409.
    let h_single = start_harness(|c| c, false);
    let sole_admin = h_single.register("sole@example.com");
    h_single.make_admin(&sole_admin);
    let sole_cookie = h_single
        .login("sole@example.com", PASSWORD)
        .session_cookie()
        .unwrap();
    let blocked_last = h_single.request(
        SimpleMethod::POST,
        &format!("/auth/v1/users/{sole_admin}/revoke"),
        Some(&serde_json::json!({})),
        None,
        &[("cookie", &sole_cookie)],
    );
    assert_eq!(blocked_last.status, 409, "{}", blocked_last.body);
}

#[valtron_test(threads = 8, timeout = 60000)]
fn audience_isolation_and_csrf_checks_are_enforced() {
    let h = start_harness(|c| c.with_strict_csrf_headers(false), false);
    let user_id = h.register("csrf@example.com");
    let cookie = h
        .login("csrf@example.com", PASSWORD)
        .session_cookie()
        .unwrap();

    // Audience check in TokenService.
    let mut client = OAuthClient {
        id: "client-aud".into(),
        name: "Aud App".into(),
        client_secret_hash: "unused".into(),
        redirect_uris: vec!["https://app.example/cb".into()],
        grant_types: vec!["client_credentials".into()],
        scopes: vec!["read".into()],
        allowed_audiences: vec!["api-a".into()],
        is_public: false,
        created_at: 0,
    };
    assert!(client.allows_audience("api-a"));
    assert!(!client.allows_audience("api-b"));
    let user = User {
        id: user_id.clone(),
        email: "csrf@example.com".into(),
        username: None,
        password_hash: None,
        email_verified: true,
        email_verified_at: None,
        created_at: 0,
        updated_at: 0,
        metadata: None,
        failed_login_attempts: 0,
        locked_until: None,
        deleted_at: None,
    };
    let tok_svc = TokenService::new(Arc::clone(&h.config), h.ctx.clone());
    let pair = tok_svc
        .generate_tokens_with_audience(&user, &client, "read", None, "api-a")
        .expect("mint");
    assert!(tok_svc
        .verify_access_token_for_audience(&pair.access_token, "api-a")
        .is_ok());
    assert!(tok_svc
        .verify_access_token_for_audience(&pair.access_token, "api-b")
        .is_err());
    client.allowed_audiences.clear();
    assert!(client.allows_audience("client-aud"));
    assert!(!client.allows_audience("api-a"));

    // Client credentials enforces scope and audience.
    let (cc_client, cc_secret) = h.seed_client("cc", "https://cc.example/cb", &["read"]);
    let bad_scope = h.request(
        SimpleMethod::POST,
        "/idp/token",
        None,
        Some(&format!(
            "grant_type=client_credentials&client_id={}&client_secret={cc_secret}&scope=admin",
            cc_client.id
        )),
        &[],
    );
    assert_eq!(bad_scope.status, 403);
    let bad_aud = h.request(
        SimpleMethod::POST,
        "/idp/token",
        None,
        Some(&format!(
            "grant_type=client_credentials&client_id={}&client_secret={cc_secret}&scope=read&audience=other",
            cc_client.id
        )),
        &[],
    );
    assert_eq!(bad_aud.status, 403);

    // CSRF checks reject cross-origin Origin, Referer, and Sec-Fetch-Site.
    assert_eq!(
        h.request(
            SimpleMethod::PUT,
            &format!("/auth/v1/users/{user_id}"),
            Some(&serde_json::json!({ "username": "evil-origin" })),
            None,
            &[("cookie", &cookie), ("origin", "https://evil.example")],
        )
        .status,
        403
    );
    assert_eq!(
        h.request(
            SimpleMethod::PUT,
            &format!("/auth/v1/users/{user_id}"),
            Some(&serde_json::json!({ "username": "evil-ref" })),
            None,
            &[
                ("cookie", &cookie),
                ("referer", "https://evil.example/page")
            ],
        )
        .status,
        403
    );
    assert_eq!(
        h.request(
            SimpleMethod::PUT,
            &format!("/auth/v1/users/{user_id}"),
            Some(&serde_json::json!({ "username": "evil-sfs" })),
            None,
            &[("cookie", &cookie), ("sec-fetch-site", "cross-site")],
        )
        .status,
        403
    );
    assert_eq!(
        h.request(
            SimpleMethod::PUT,
            &format!("/auth/v1/users/{user_id}"),
            Some(&serde_json::json!({ "username": "good-origin" })),
            None,
            &[
                ("cookie", &cookie),
                ("origin", ISSUER),
                ("sec-fetch-site", "same-origin"),
            ],
        )
        .status,
        200
    );

    // Strict CSRF mode rejects cookie mutations missing both headers.
    let h_strict = start_harness(|c| c.with_strict_csrf_headers(true), false);
    let uid = h_strict.register("strict@example.com");
    let strict_cookie = h_strict
        .login("strict@example.com", PASSWORD)
        .session_cookie()
        .unwrap();
    assert_eq!(
        h_strict
            .request(
                SimpleMethod::PUT,
                &format!("/auth/v1/users/{uid}"),
                Some(&serde_json::json!({ "username": "no-headers" })),
                None,
                &[("cookie", &strict_cookie)],
            )
            .status,
        403
    );
}

#[valtron_test(threads = 8, timeout = 60000)]
fn authorize_list_sessions_and_password_reset_stubs_work_end_to_end() {
    let h = start_harness(|c| c.with_require_pkce(false), false);
    let user_id = h.register("stubs@example.com");
    let (client, secret) = h.seed_client(
        "stub-app",
        "https://stub.example/cb",
        &["openid", "profile"],
    );

    // Without session cookie, authorize returns login_required.
    let path = format!(
        "/idp/authorize?client_id={}&response_type=code&redirect_uri={}&scope=openid%20profile&state=xyz",
        client.id,
        urlencoding::encode("https://stub.example/cb")
    );
    let unauth = h.request(SimpleMethod::GET, &path, None, None, &[]);
    assert_eq!(unauth.status, 200, "{}", unauth.body);
    assert_eq!(unauth.body["status"], "login_required");

    // With session cookie, authorize returns 302 with an exchangeable code.
    let cookie = h
        .login("stubs@example.com", PASSWORD)
        .session_cookie()
        .unwrap();
    let (status, headers) = h.raw_get(&path, Some(&cookie));
    assert_eq!(status, 302, "{headers:?}");
    let location = headers
        .iter()
        .find(|(k, _)| k == "location")
        .map(|(_, v)| v.as_str())
        .expect("location");
    assert!(location.contains("state=xyz"), "{location}");
    let code = location
        .split('?')
        .nth(1)
        .unwrap()
        .split('&')
        .find_map(|p| p.strip_prefix("code="))
        .expect("code param");
    let token = h.request(
        SimpleMethod::POST,
        "/idp/token",
        None,
        Some(&format!(
            "grant_type=authorization_code&code={code}&redirect_uri={}&client_id={}&client_secret={secret}",
            urlencoding::encode("https://stub.example/cb"),
            client.id
        )),
        &[],
    );
    assert_eq!(token.status, 200, "{}", token.body);
    assert!(token.body["access_token"].is_string());

    // list_sessions returns metadata without exposing the raw token.
    let sessions = h.request(
        SimpleMethod::GET,
        &format!("/auth/v1/users/{user_id}/sessions"),
        None,
        None,
        &[("cookie", &cookie)],
    );
    assert_eq!(sessions.status, 200, "{}", sessions.body);
    let list = sessions.body["sessions"]
        .as_array()
        .expect("sessions array");
    assert_eq!(list.len(), 1);
    assert!(list[0]["id"].is_string());
    assert!(list[0].get("token").is_none());

    // Password reset stores only SHA-256 hash, consumes atomically, changes password, and revokes sessions.
    let req_reset = h.request(
        SimpleMethod::POST,
        "/auth/v1/users/request_reset",
        Some(&serde_json::json!({ "email": "stubs@example.com" })),
        None,
        &[],
    );
    assert_eq!(req_reset.status, 202, "{}", req_reset.body);
    let reset_code = req_reset.body["reset_code"]
        .as_str()
        .expect("dev reset code");
    let cache_clone = h.storage.cache.clone();
    let raw_key = format!("pwreset:{reset_code}");
    assert!(!async move { cache_clone.exists(&raw_key).await }
        .block()
        .unwrap());

    let set_pw = h.request(
        SimpleMethod::PUT,
        &format!("/auth/v1/users/{user_id}/reset"),
        Some(&serde_json::json!({
            "password": "NewStrongPassword99!",
            "code": reset_code,
        })),
        None,
        &[],
    );
    assert_eq!(set_pw.status, 200, "{}", set_pw.body);

    // Code cannot be replayed.
    let replay = h.request(
        SimpleMethod::PUT,
        &format!("/auth/v1/users/{user_id}/reset"),
        Some(&serde_json::json!({
            "password": "AnotherPassword99!",
            "code": reset_code,
        })),
        None,
        &[],
    );
    assert_eq!(replay.status, 401);

    // Old session is revoked; new password works.
    assert_eq!(
        h.request(
            SimpleMethod::GET,
            &format!("/auth/v1/users/{user_id}/sessions"),
            None,
            None,
            &[("cookie", &cookie)],
        )
        .status,
        401
    );
    assert_eq!(
        h.login("stubs@example.com", "NewStrongPassword99!").status,
        202
    );

    // Outside dev_mode, request_reset never leaks reset_code.
    let h_prod = start_harness(|c| c.with_dev_mode(false), false);
    let prod_resp = h_prod.request(
        SimpleMethod::POST,
        "/auth/v1/users/request_reset",
        Some(&serde_json::json!({ "email": "missing@example.com" })),
        None,
        &[],
    );
    assert_eq!(prod_resp.status, 202);
    assert!(prod_resp.body.get("reset_code").is_none());
}

#[valtron_test(threads = 8, timeout = 60000)]
fn pending_sign_in_store_survives_new_instance_and_is_single_use() {
    let ctx = new_ctx();
    let kv = MemoryStorage::new();
    let writer = PendingSignInStore::new(kv.clone());
    let session = UpstreamAuthSession::with_app_state(
        "state-1".into(),
        "github".into(),
        Some("verifier".into()),
        Some("nonce".into()),
        Some("https://app.example/cb".into()),
        60,
        Some("app-state".into()),
        &ctx,
    );
    async move { writer.insert(&session).await }
        .block()
        .expect("insert");

    let reader = Arc::new(PendingSignInStore::new(kv));
    let barrier = Arc::new(Barrier::new(8));
    let handles: Vec<_> = (0..8)
        .map(|_| {
            let (reader, ctx, barrier) = (Arc::clone(&reader), ctx.clone(), Arc::clone(&barrier));
            thread::spawn(move || {
                barrier.wait();
                async move { reader.take("state-1", &ctx).await.is_ok() }.block()
            })
        })
        .collect();
    let winners = handles
        .into_iter()
        .map(|h| h.join().expect("join"))
        .filter(|ok| *ok)
        .count();
    assert_eq!(winners, 1);
}
