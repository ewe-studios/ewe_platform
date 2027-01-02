//! End-to-end deterministic tests for Google, Facebook, and X OAuth 2.0 / OIDC
//! social login, public provider discovery, replay/tampering rejection, real
//! [`UpstreamIdentityProvider`] tenant invitation activation, and `GET` magic
//! link verification.

#![recursion_limit = "512"]

use std::collections::BTreeMap;
use std::net::TcpListener;
use std::sync::{Arc, Mutex};

use base64::engine::general_purpose::{STANDARD as BASE64_STANDARD, URL_SAFE_NO_PAD};
use base64::Engine as _;
use foundation_auth::server::handlers::{HandlerResponse, IdpError, IdpHandlerCore};
use foundation_auth::server::services::{ProviderCrypto, ProviderService};
use foundation_auth::server::storage::HandlerStorage;
use foundation_auth::server::IdpConfig;
use foundation_auth::{JwtSigningKey, UpstreamProvider};
use foundation_context::{Ctx, MonotonicClock};
use foundation_core::io::ioutils::SharedByteBufferStream;
use foundation_core::valtron::valtron_test;
use foundation_db::{MemoryStorage, QueryStore, StorageBackend, StorageProvider};
use foundation_email::{EmailSender, MemoryEmailSender};
use foundation_http::native::serve::{Serve, ServeFactory};
use foundation_http::native::server::{HttpServer, ServerConfig};
use foundation_http::shared::app::HttpApp;
use foundation_http::shared::serve::ConnectionResult;
use foundation_http::{ShutdownSignal, SimpleIncomingRequest, SimpleMethod};
use foundation_netio::http::Uri;
use foundation_netio::netcap::{ConnectionContext, RawStream};
use foundation_netio::shared::client::body_reader::try_collect_bytes;
use foundation_netio::shared::http::{
    Http11, Proto, RenderHttp, SendSafeBody, SimpleHeader, SimpleOutgoingResponse, SimpleUrl,
    Status,
};
use jwt_simple::prelude::Ed25519KeyPair;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use tempfile::TempDir;

const IDP_ISSUER: &str = "https://auth.example.test";
const STRONG_PASS: &str = "ValidPass123!";
const SETUP_SECRET: &str = "social-e2e-setup-secret";
const GOOGLE_CLIENT_ID: &str = "google-client-id";
const GOOGLE_CLIENT_SECRET: &str = "google-client-secret-super-private";
const FACEBOOK_CLIENT_ID: &str = "facebook-client-id";
const FACEBOOK_CLIENT_SECRET: &str = "facebook-client-secret-super-private";
const X_CLIENT_ID: &str = "x-client-id";
const X_CLIENT_SECRET: &str = "x-client-secret-super-private";
const MOCK_KEY_ID: &str = "mock-google-k1";

// ===========================================================================
// Loopback Mock OAuth 2.0 / OIDC Server (Google + Facebook + X)
// ===========================================================================

#[derive(Clone, Debug)]
struct IssuedCode {
    provider: String,
    pkce_challenge: Option<String>,
    nonce: Option<String>,
    redirect_uri: String,
    subject: String,
    email: Option<String>,
    name: String,
    username: Option<String>,
    consumed: bool,
}

struct MockOAuthState {
    origin: String,
    ctx: Ctx,
    google_signing: JwtSigningKey,
    codes: Mutex<BTreeMap<String, IssuedCode>>,
    tokens: Mutex<BTreeMap<String, Value>>,
    next_seq: Mutex<u64>,
    x_include_email: Mutex<bool>,
}

impl MockOAuthState {
    fn new(origin: String, ctx: Ctx) -> Self {
        Self {
            origin,
            ctx,
            google_signing: JwtSigningKey::Ed25519(
                Ed25519KeyPair::generate().with_key_id(MOCK_KEY_ID),
            ),
            codes: Mutex::new(BTreeMap::new()),
            tokens: Mutex::new(BTreeMap::new()),
            next_seq: Mutex::new(1),
            x_include_email: Mutex::new(false),
        }
    }

    fn next_seq(&self) -> u64 {
        let mut guard = self.next_seq.lock().expect("lock seq");
        let current = *guard;
        *guard += 1;
        current
    }

    fn google_jwks(&self) -> Value {
        let bytes = match &self.google_signing {
            JwtSigningKey::Ed25519(kp) => kp.public_key().to_bytes(),
            _ => unreachable!("mock server uses Ed25519"),
        };
        json!({
            "keys": [{
                "kty": "OKP",
                "crv": "Ed25519",
                "use": "sig",
                "kid": MOCK_KEY_ID,
                "alg": "EdDSA",
                "x": URL_SAFE_NO_PAD.encode(bytes),
            }]
        })
    }

    fn google_discovery(&self) -> Value {
        let base = format!("{}/google", self.origin);
        json!({
            "issuer": base,
            "authorization_endpoint": format!("{base}/authorize"),
            "token_endpoint": format!("{base}/token"),
            "userinfo_endpoint": format!("{base}/userinfo"),
            "jwks_uri": format!("{base}/jwks"),
            "response_types_supported": ["code"],
            "subject_types_supported": ["public"],
            "id_token_signing_alg_values_supported": ["EdDSA"],
            "code_challenge_methods_supported": ["S256"],
            "scopes_supported": ["openid", "email", "profile"],
        })
    }

    fn register_code(&self, code: String, entry: IssuedCode) {
        self.codes.lock().expect("lock codes").insert(code, entry);
    }

    fn set_x_include_email(&self, include: bool) {
        *self.x_include_email.lock().expect("lock x_include_email") = include;
    }
}

struct MockOAuthHandler {
    state: Arc<MockOAuthState>,
}

impl ServeFactory for MockOAuthHandler {
    fn create(ctx: &Ctx) -> Self {
        let state = ctx
            .get::<Arc<MockOAuthState>>()
            .expect("Arc<MockOAuthState> in Ctx");
        Self {
            state: Arc::clone(&*state),
        }
    }
}

impl Serve for MockOAuthHandler {
    fn serve(
        &self,
        _ctx: Ctx,
        mut req: SimpleIncomingRequest,
        conn: SharedByteBufferStream<RawStream>,
    ) -> ConnectionResult {
        let url = req.request_url.url.clone();
        let (path, query_str) = url.split_once('?').unwrap_or((url.as_str(), ""));
        let query = parse_pairs(query_str);
        let body = req.body.take().map_or_else(String::new, read_raw_body);
        let form = parse_pairs(&body);
        let auth_header = req
            .headers
            .iter()
            .find(|(k, _)| k.to_string().eq_ignore_ascii_case("authorization"))
            .and_then(|(_, v)| v.first())
            .cloned();

        match path {
            "/google/.well-known/openid-configuration" => {
                send_json(conn, 200, &self.state.google_discovery())
            }
            "/google/jwks" => send_json(conn, 200, &self.state.google_jwks()),
            "/google/token" => self.handle_token(conn, "google", &form, auth_header.as_deref()),
            "/google/userinfo" | "/x/2/users/me" => {
                self.handle_userinfo(conn, auth_header.as_deref())
            }
            "/facebook/oauth/access_token" => {
                self.handle_token(conn, "facebook", &form, auth_header.as_deref())
            }
            "/facebook/me" => {
                if pair(&query, "fields") != Some("id,name,email") {
                    return send_json(
                        conn,
                        400,
                        &json!({ "error": "missing fields=id,name,email" }),
                    );
                }
                self.handle_userinfo(conn, auth_header.as_deref())
            }
            "/x/2/oauth2/token" => self.handle_token(conn, "x", &form, auth_header.as_deref()),
            _ => send_json(
                conn,
                404,
                &json!({ "error": "unknown mock route", "path": path }),
            ),
        }
    }
}

impl MockOAuthHandler {
    #[allow(clippy::too_many_lines)]
    fn handle_token(
        &self,
        conn: SharedByteBufferStream<RawStream>,
        provider: &str,
        form: &[(String, String)],
        auth_header: Option<&str>,
    ) -> ConnectionResult {
        if pair(form, "grant_type") != Some("authorization_code") {
            return send_json(conn, 400, &json!({ "error": "unsupported_grant_type" }));
        }
        let Some(code) = pair(form, "code") else {
            return send_json(conn, 400, &json!({ "error": "missing_code" }));
        };

        // Verify client authentication per provider specification.
        match provider {
            "google" => {
                if pair(form, "client_id") != Some(GOOGLE_CLIENT_ID)
                    || pair(form, "client_secret") != Some(GOOGLE_CLIENT_SECRET)
                {
                    return send_json(conn, 401, &json!({ "error": "invalid_client" }));
                }
            }
            "facebook" => {
                if pair(form, "client_id") != Some(FACEBOOK_CLIENT_ID)
                    || pair(form, "client_secret") != Some(FACEBOOK_CLIENT_SECRET)
                {
                    return send_json(conn, 401, &json!({ "error": "invalid_client" }));
                }
            }
            "x" => {
                // X OAuth 2.0 confidential clients authenticate via HTTP Basic header
                // and must supply PKCE code_verifier.
                let expected_basic = format!(
                    "Basic {}",
                    BASE64_STANDARD.encode(format!("{X_CLIENT_ID}:{X_CLIENT_SECRET}"))
                );
                if auth_header != Some(expected_basic.as_str()) {
                    return send_json(conn, 401, &json!({ "error": "invalid_x_basic_auth" }));
                }
                if pair(form, "client_secret").is_some() {
                    return send_json(
                        conn,
                        400,
                        &json!({ "error": "x_client_secret_must_use_basic_header" }),
                    );
                }
                if pair(form, "code_verifier").is_none() {
                    return send_json(conn, 400, &json!({ "error": "x_requires_pkce_verifier" }));
                }
            }
            _ => return send_json(conn, 400, &json!({ "error": "unknown_provider" })),
        }

        let issued = {
            let mut codes = self.state.codes.lock().expect("lock codes");
            let Some(entry) = codes.get_mut(code) else {
                return send_json(conn, 400, &json!({ "error": "invalid_grant" }));
            };
            if entry.consumed || entry.provider != provider {
                return send_json(
                    conn,
                    400,
                    &json!({ "error": "code_replayed_or_mismatched" }),
                );
            }
            if pair(form, "redirect_uri") != Some(entry.redirect_uri.as_str()) {
                return send_json(conn, 400, &json!({ "error": "redirect_uri_mismatch" }));
            }
            if let Some(expected_challenge) = entry.pkce_challenge.as_deref() {
                let Some(verifier) = pair(form, "code_verifier") else {
                    return send_json(conn, 400, &json!({ "error": "missing_code_verifier" }));
                };
                if pkce_s256(verifier) != expected_challenge {
                    return send_json(conn, 400, &json!({ "error": "pkce_mismatch" }));
                }
            }
            entry.consumed = true;
            entry.clone()
        };

        let access_token = format!("mock-{provider}-token-{}", self.state.next_seq());
        let profile = match provider {
            "google" => json!({
                "sub": issued.subject,
                "email": issued.email,
                "email_verified": true,
                "name": issued.name,
                "preferred_username": issued.username.clone().unwrap_or_else(|| "googleuser".into()),
            }),
            "facebook" => json!({
                "id": issued.subject,
                "name": issued.name,
                "email": issued.email,
            }),
            "x" => {
                let mut data = json!({
                    "id": issued.subject,
                    "name": issued.name,
                    "username": issued.username.clone().unwrap_or_else(|| "xuser".into()),
                });
                if let Some(email) = &issued.email {
                    data["confirmed_email"] = json!(email);
                }
                json!({ "data": data })
            }
            _ => json!({}),
        };
        self.state
            .tokens
            .lock()
            .expect("lock tokens")
            .insert(access_token.clone(), profile);

        let mut token_body = json!({
            "access_token": access_token,
            "token_type": "Bearer",
            "expires_in": 3600,
        });
        if provider == "google" {
            let now = self
                .state
                .ctx
                .clock()
                .wall_now()
                .duration_since(foundation_context::SystemTime::UNIX_EPOCH)
                .map_or(0, |d| d.as_secs());
            let mut claims = json!({
                "iss": format!("{}/google", self.state.origin),
                "sub": issued.subject,
                "aud": GOOGLE_CLIENT_ID,
                "email": issued.email,
                "email_verified": true,
                "name": issued.name,
                "exp": now + 300,
                "iat": now,
            });
            if let Some(nonce) = issued.nonce {
                claims["nonce"] = json!(nonce);
            }
            let id_token = self
                .state
                .google_signing
                .sign_claims(&claims, &self.state.ctx)
                .expect("sign mock id_token");
            token_body["id_token"] = json!(id_token);
        }

        send_json(conn, 200, &token_body)
    }

    fn handle_userinfo(
        &self,
        conn: SharedByteBufferStream<RawStream>,
        auth_header: Option<&str>,
    ) -> ConnectionResult {
        let Some(token) = auth_header.and_then(|h| h.strip_prefix("Bearer ")) else {
            return send_json(conn, 401, &json!({ "error": "missing_bearer" }));
        };
        let profile = self
            .state
            .tokens
            .lock()
            .expect("lock tokens")
            .get(token)
            .cloned();
        match profile {
            Some(p) => send_json(conn, 200, &p),
            None => send_json(conn, 401, &json!({ "error": "invalid_token" })),
        }
    }
}

struct MockOAuthServer {
    origin: String,
    state: Arc<MockOAuthState>,
    shutdown: Arc<ShutdownSignal>,
    handle: Option<std::thread::JoinHandle<()>>,
}

impl Drop for MockOAuthServer {
    fn drop(&mut self) {
        self.shutdown.turn_on();
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}

impl MockOAuthServer {
    fn start(ctx: Ctx) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock oauth");
        let addr = listener.local_addr().expect("mock oauth addr");
        let origin = format!("http://{addr}");
        let state = Arc::new(MockOAuthState::new(origin.clone(), ctx.clone()));

        let mut app: HttpApp<Arc<dyn Serve>> = HttpApp::new_serve();
        app.ctx = ctx;
        app.ctx.store(Arc::clone(&state));
        for path in [
            "/google/.well-known/openid-configuration",
            "/google/jwks",
            "/google/token",
            "/google/userinfo",
            "/facebook/oauth/access_token",
            "/facebook/me",
            "/x/2/oauth2/token",
            "/x/2/users/me",
        ] {
            app.route_any::<MockOAuthHandler>(path);
        }

        let server = HttpServer::with_config(app, &addr.to_string(), ServerConfig::defaults());
        let shutdown = Arc::new(ShutdownSignal::new());
        let shutdown_thread = Arc::clone(&shutdown);
        let handle = std::thread::spawn(move || {
            server.serve_with_listener(&listener, &shutdown_thread);
        });
        Self {
            origin,
            state,
            shutdown,
            handle: Some(handle),
        }
    }

    fn issue_code_from_authorize_redirect(
        &self,
        provider: &str,
        location: &str,
        subject: &str,
        email: Option<&str>,
        name: &str,
        username: Option<&str>,
    ) -> (String, String) {
        let (_, query_str) = location.split_once('?').expect("authorize query string");
        let query = parse_pairs(query_str);
        let state = pair(&query, "state").expect("state param").to_string();
        let redirect_uri = pair(&query, "redirect_uri")
            .expect("redirect_uri param")
            .to_string();
        let pkce_challenge = pair(&query, "code_challenge").map(String::from);
        let nonce = pair(&query, "nonce").map(String::from);
        let code = format!("mock-{provider}-code-{}", self.state.next_seq());
        self.state.register_code(
            code.clone(),
            IssuedCode {
                provider: provider.to_string(),
                pkce_challenge,
                nonce,
                redirect_uri,
                subject: subject.to_string(),
                email: email.map(String::from),
                name: name.to_string(),
                username: username.map(String::from),
                consumed: false,
            },
        );
        (code, state)
    }
}

// ===========================================================================
// Test Harness Helpers
// ===========================================================================

struct TestHarness {
    core: IdpHandlerCore<MemoryStorage>,
    provider_service: Arc<ProviderService<dyn QueryStore>>,
    email_sender: Arc<MemoryEmailSender>,
    ctx: Ctx,
    _dir: TempDir,
}

impl TestHarness {
    async fn new(seed: u64) -> Self {
        let dir = tempfile::tempdir().expect("tempdir");
        let db_path = dir.path().join("social_e2e.db");
        let ctx = Ctx::fixed(Arc::new(MonotonicClock::new()));
        ctx.store(foundation_testing::dst::simulated_env(&ctx, seed));

        let provider = StorageProvider::new(StorageBackend::Turso {
            url: db_path.to_str().expect("utf8 path").to_string(),
            ctx: ctx.clone().into(),
        })
        .await
        .expect("migrated turso store");
        let query_store: Arc<dyn QueryStore> = Arc::new(provider);
        let storage = Arc::new(HandlerStorage::new(
            Arc::clone(&query_store),
            MemoryStorage::new(),
            ctx.clone(),
        ));
        let mut methods = BTreeMap::new();
        for method in foundation_auth::server::SignInMethod::ALL {
            methods.insert(method.as_str().to_string(), true);
        }
        foundation_auth::server::SignInPolicyService::new(Arc::clone(&query_store), ctx.clone())
            .update_instance_policy(
                "test-setup",
                &foundation_auth::server::UpdateSignInPolicyRequest {
                    methods: Some(methods),
                    registration_mode: Some(foundation_auth::server::RegistrationMode::Open),
                    ..Default::default()
                },
            )
            .await
            .expect("enable sign-in methods for social e2e test");
        let provider_service: Arc<ProviderService<dyn QueryStore>> =
            Arc::new(ProviderService::new(
                Arc::clone(&query_store),
                ProviderCrypto::from_key_bytes([7u8; 32], "k1"),
                ctx.clone(),
            ));
        let email_sender = Arc::new(MemoryEmailSender::new());
        let config = Arc::new(
            IdpConfig::new(IDP_ISSUER.to_string(), &ctx)
                .expect("config")
                .with_dev_mode(true)
                .with_platform_setup_secret(SETUP_SECRET)
                .with_platform_owner_email("owner@platform.test"),
        );
        let core = IdpHandlerCore::new(config, storage, ctx.clone())
            .with_social_login_enabled(true)
            .with_provider_service(Arc::clone(&provider_service))
            .with_email_sender(Arc::clone(&email_sender) as Arc<dyn EmailSender>);

        Self {
            core,
            provider_service,
            email_sender,
            ctx,
            _dir: dir,
        }
    }

    async fn seed_all_three(&self, mock: &MockOAuthServer) {
        let google = UpstreamProvider::google_with_issuer(
            GOOGLE_CLIENT_ID,
            format!("{}/google", mock.origin),
        );
        self.provider_service
            .create(google)
            .await
            .expect("create google");
        self.provider_service
            .set_secret("google", GOOGLE_CLIENT_SECRET)
            .await
            .expect("set google secret");

        let facebook = UpstreamProvider::facebook_with_base_url(
            FACEBOOK_CLIENT_ID,
            format!("{}/facebook", mock.origin),
        );
        self.provider_service
            .create(facebook)
            .await
            .expect("create facebook");
        self.provider_service
            .set_secret("facebook", FACEBOOK_CLIENT_SECRET)
            .await
            .expect("set facebook secret");

        let x = UpstreamProvider::x_with_base_url(X_CLIENT_ID, format!("{}/x", mock.origin));
        self.provider_service.create(x).await.expect("create x");
        self.provider_service
            .set_secret("x", X_CLIENT_SECRET)
            .await
            .expect("set x secret");
    }

    async fn dispatch(
        &self,
        method: SimpleMethod,
        path: &str,
        body: Option<&Value>,
        cookie: Option<&str>,
    ) -> Result<HandlerResponse, IdpError> {
        let mut headers: BTreeMap<SimpleHeader, Vec<String>> = BTreeMap::new();
        if let Some(c) = cookie {
            headers.insert(SimpleHeader::COOKIE, vec![c.to_string()]);
        }
        let send_body = body.map(|json| {
            headers.insert(
                SimpleHeader::CONTENT_TYPE,
                vec!["application/json".to_string()],
            );
            SendSafeBody::Bytes(serde_json::to_vec(json).expect("json body"))
        });
        let req = SimpleIncomingRequest {
            proto: Proto::HTTP11,
            request_uri: Uri::parse(path).expect("parse uri"),
            request_url: SimpleUrl::url_with_query(path),
            body: send_body,
            body_readiness: None,
            headers,
            method,
            extensions: None,
            connection: Arc::new(ConnectionContext::default()),
        };
        self.core.dispatch(&self.ctx, &req).await
    }
}

fn header_value<'a>(resp: &'a HandlerResponse, name: &str) -> Option<&'a str> {
    resp.headers
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case(name))
        .map(|(_, v)| v.as_str())
}

fn extract_session_cookie(resp: &HandlerResponse) -> String {
    resp.headers
        .iter()
        .find(|(k, v)| k.eq_ignore_ascii_case("set-cookie") && v.starts_with("session_token="))
        .and_then(|(_, v)| v.split(';').next().map(str::to_string))
        .expect("session_token Set-Cookie header")
}

fn pkce_s256(verifier: &str) -> String {
    let digest = Sha256::digest(verifier.as_bytes());
    URL_SAFE_NO_PAD.encode(digest)
}

fn parse_pairs(raw: &str) -> Vec<(String, String)> {
    raw.split('&')
        .filter(|s| !s.is_empty())
        .map(|kv| {
            let (k, v) = kv.split_once('=').unwrap_or((kv, ""));
            let dec = |s: &str| {
                urlencoding::decode(&s.replace('+', " "))
                    .map_or_else(|_| s.to_string(), std::borrow::Cow::into_owned)
            };
            (dec(k), dec(v))
        })
        .collect()
}

fn pair<'a>(pairs: &'a [(String, String)], key: &str) -> Option<&'a str> {
    pairs
        .iter()
        .find(|(k, _)| k == key)
        .map(|(_, v)| v.as_str())
}

fn read_raw_body(body: SendSafeBody) -> String {
    match body {
        SendSafeBody::Text(s) => s,
        SendSafeBody::Bytes(b) => String::from_utf8_lossy(&b).into_owned(),
        other => {
            let bytes = try_collect_bytes(other).expect("read mock body stream");
            String::from_utf8_lossy(&bytes).into_owned()
        }
    }
}

fn send_json(
    mut conn: SharedByteBufferStream<RawStream>,
    status: u16,
    body: &Value,
) -> ConnectionResult {
    let bytes = serde_json::to_vec(body).expect("serialize mock json");
    let st = match status {
        200 => Status::OK,
        302 => Status::Found,
        400 => Status::BadRequest,
        401 => Status::Unauthorized,
        404 => Status::NotFound,
        500 => Status::InternalServerError,
        other => Status::Numbered(usize::from(other), String::new()),
    };
    let Ok(resp) = SimpleOutgoingResponse::builder()
        .with_status(st)
        .add_header(SimpleHeader::CONTENT_TYPE, "application/json")
        .with_body(SendSafeBody::Bytes(bytes))
        .build()
    else {
        return ConnectionResult::Close(None);
    };
    let _ = Http11::response(resp).http_render_to_writer(&mut conn);
    ConnectionResult::Close(None)
}

// ===========================================================================
// Tests
// ===========================================================================

#[valtron_test(threads = 4, timeout = 60000)]
async fn social_providers_endpoint_lists_only_active_providers_without_secrets() {
    let harness = TestHarness::new(101).await;
    let mock = MockOAuthServer::start(harness.ctx.clone());

    // Initially zero providers are configured.
    let empty = harness
        .dispatch(SimpleMethod::GET, "/auth/v1/social/providers", None, None)
        .await
        .expect("empty providers");
    assert_eq!(empty.status, 200);
    assert_eq!(empty.body["providers"], json!([]));

    // Seed Google, Facebook, X (active) and one inactive provider.
    harness.seed_all_three(&mock).await;
    let mut inactive = UpstreamProvider::google_with_issuer("inactive-client", &mock.origin);
    inactive.id = "inactive_demo".into();
    inactive.name = "Inactive Demo".into();
    inactive.is_active = false;
    harness
        .provider_service
        .create(inactive)
        .await
        .expect("create inactive");

    let list = harness
        .dispatch(SimpleMethod::GET, "/auth/v1/social/providers", None, None)
        .await
        .expect("active providers");
    assert_eq!(list.status, 200);
    let serialized = list.body.to_string();
    assert!(!serialized.contains(GOOGLE_CLIENT_SECRET));
    assert!(!serialized.contains(FACEBOOK_CLIENT_SECRET));
    assert!(!serialized.contains(X_CLIENT_SECRET));
    assert!(!serialized.contains("client_secret"));
    assert!(!serialized.contains("inactive_demo"));

    assert_eq!(
        list.body["providers"],
        json!([
            {
                "id": "facebook",
                "name": "Facebook",
                "authorize_url_path": "/auth/v1/social/facebook/authorize"
            },
            {
                "id": "google",
                "name": "Google",
                "authorize_url_path": "/auth/v1/social/google/authorize"
            },
            {
                "id": "x",
                "name": "X",
                "authorize_url_path": "/auth/v1/social/x/authorize"
            }
        ])
    );
}

#[valtron_test(threads = 4, timeout = 60000)]
async fn google_oidc_direct_flow_verifies_pkce_nonce_and_rejects_replay_and_tampering() {
    let harness = TestHarness::new(102).await;
    let mock = MockOAuthServer::start(harness.ctx.clone());
    harness.seed_all_three(&mock).await;

    // 1. Start Google authorization.
    let auth = harness
        .dispatch(
            SimpleMethod::GET,
            "/auth/v1/social/google/authorize?return_to=%2Fdashboard",
            None,
            None,
        )
        .await
        .expect("google authorize");
    assert_eq!(auth.status, 302);
    let location = header_value(&auth, "location").expect("Location header");
    assert!(location.starts_with(&format!("{}/google/authorize?", mock.origin)));
    let (_, query_str) = location.split_once('?').expect("query");
    let query = parse_pairs(query_str);
    assert_eq!(pair(&query, "scope"), Some("openid email profile"));
    assert_eq!(pair(&query, "code_challenge_method"), Some("S256"));
    assert!(pair(&query, "code_challenge").is_some());
    assert!(pair(&query, "state").is_some());
    assert!(pair(&query, "nonce").is_some());

    let (code, state) = mock.issue_code_from_authorize_redirect(
        "google",
        location,
        "google-sub-alice",
        Some("alice.google@example.test"),
        "Alice Google",
        Some("alice_g"),
    );

    // 2. Tampered state is rejected.
    let tampered = harness
        .dispatch(
            SimpleMethod::GET,
            &format!("/auth/v1/social/google/callback?code={code}&state=tampered-state"),
            None,
            None,
        )
        .await;
    assert!(matches!(tampered, Err(IdpError::BadRequest(_))));

    // 3. Valid callback creates/links user, sets session cookie, and redirects to /dashboard.
    let callback_url = format!(
        "/auth/v1/social/google/callback?code={}&state={}",
        urlencoding::encode(&code),
        urlencoding::encode(&state)
    );
    let cb = harness
        .dispatch(SimpleMethod::GET, &callback_url, None, None)
        .await
        .expect("google callback");
    assert_eq!(cb.status, 302);
    assert_eq!(header_value(&cb, "location"), Some("/dashboard"));
    let cookie = extract_session_cookie(&cb);
    assert!(cookie.starts_with("session_token="));

    // 4. Replaying the exact same state/code is rejected!
    let replay = harness
        .dispatch(SimpleMethod::GET, &callback_url, None, None)
        .await;
    assert!(matches!(replay, Err(IdpError::BadRequest(_))));

    // 5. PKCE mismatch is rejected when upstream detects wrong code_challenge!
    let auth2 = harness
        .dispatch(
            SimpleMethod::GET,
            "/auth/v1/social/google/authorize?return_to=%2Fdashboard",
            None,
            None,
        )
        .await
        .expect("google authorize 2");
    let loc2 = header_value(&auth2, "location").expect("loc2");
    let (code2, state2) = mock.issue_code_from_authorize_redirect(
        "google",
        loc2,
        "google-sub-bob",
        Some("bob.google@example.test"),
        "Bob Google",
        Some("bob_g"),
    );
    // Corrupt stored PKCE challenge on the mock so verifier check fails.
    mock.state
        .codes
        .lock()
        .expect("lock")
        .get_mut(&code2)
        .expect("code2")
        .pkce_challenge = Some("corrupted-pkce-challenge".to_string());
    let pkce_fail = harness
        .dispatch(
            SimpleMethod::GET,
            &format!("/auth/v1/social/google/callback?code={code2}&state={state2}"),
            None,
            None,
        )
        .await;
    assert!(matches!(pkce_fail, Err(IdpError::BadRequest(_))));
}

#[valtron_test(threads = 4, timeout = 60000)]
async fn facebook_oauth2_direct_flow_verifies_pkce_graph_me_and_rejects_replay() {
    let harness = TestHarness::new(103).await;
    let mock = MockOAuthServer::start(harness.ctx.clone());
    harness.seed_all_three(&mock).await;

    let auth = harness
        .dispatch(
            SimpleMethod::GET,
            "/auth/v1/social/facebook/authorize?return_to=%2Fdashboard",
            None,
            None,
        )
        .await
        .expect("facebook authorize");
    assert_eq!(auth.status, 302);
    let location = header_value(&auth, "location").expect("Location");
    assert!(location.starts_with(&format!("{}/facebook/dialog/oauth?", mock.origin)));
    let (_, query_str) = location.split_once('?').expect("query");
    let query = parse_pairs(query_str);
    assert_eq!(pair(&query, "scope"), Some("email public_profile"));
    assert_eq!(pair(&query, "code_challenge_method"), Some("S256"));
    assert!(pair(&query, "code_challenge").is_some());
    assert!(pair(&query, "state").is_some());

    let (code, state) = mock.issue_code_from_authorize_redirect(
        "facebook",
        location,
        "fb-user-42",
        Some("fiona.fb@example.test"),
        "Fiona Facebook",
        None,
    );

    // Cross-provider callback mismatch rejected.
    let cross = harness
        .dispatch(
            SimpleMethod::GET,
            &format!("/auth/v1/social/google/callback?code={code}&state={state}"),
            None,
            None,
        )
        .await;
    assert!(matches!(cross, Err(IdpError::BadRequest(_))));

    // Fresh flow completes end-to-end.
    let auth2 = harness
        .dispatch(
            SimpleMethod::GET,
            "/auth/v1/social/facebook/authorize?return_to=%2Fdashboard",
            None,
            None,
        )
        .await
        .expect("facebook authorize 2");
    let loc2 = header_value(&auth2, "location").expect("Location 2");
    let (code2, state2) = mock.issue_code_from_authorize_redirect(
        "facebook",
        loc2,
        "fb-user-42",
        Some("fiona.fb@example.test"),
        "Fiona Facebook",
        None,
    );

    let cb_url = format!("/auth/v1/social/facebook/callback?code={code2}&state={state2}");
    let cb = harness
        .dispatch(SimpleMethod::GET, &cb_url, None, None)
        .await
        .expect("facebook callback");
    assert_eq!(cb.status, 302);
    assert_eq!(header_value(&cb, "location"), Some("/dashboard"));
    let cookie = extract_session_cookie(&cb);
    assert!(cookie.starts_with("session_token="));

    // Replayed state is rejected.
    let replay = harness
        .dispatch(SimpleMethod::GET, &cb_url, None, None)
        .await;
    assert!(matches!(replay, Err(IdpError::BadRequest(_))));
}

#[valtron_test(threads = 4, timeout = 60000)]
async fn x_oauth2_direct_flow_verifies_mandatory_pkce_basic_auth_missing_email_and_replay() {
    let harness = TestHarness::new(104).await;
    let mock = MockOAuthServer::start(harness.ctx.clone());
    harness.seed_all_three(&mock).await;
    mock.state.set_x_include_email(false);

    // 1. X authorization via `/auth/v1/social/x/authorize` enforces PKCE S256.
    let auth = harness
        .dispatch(
            SimpleMethod::GET,
            "/auth/v1/social/x/authorize?return_to=%2Fdashboard",
            None,
            None,
        )
        .await
        .expect("x authorize");
    assert_eq!(auth.status, 302);
    let location = header_value(&auth, "location").expect("Location");
    assert!(location.starts_with(&format!("{}/x/i/oauth2/authorize?", mock.origin)));
    let (_, query_str) = location.split_once('?').expect("query");
    let query = parse_pairs(query_str);
    assert_eq!(pair(&query, "scope"), Some("users.read tweet.read"));
    assert_eq!(pair(&query, "code_challenge_method"), Some("S256"));
    assert!(pair(&query, "code_challenge").is_some());

    // First X user has NO email returned by `/2/users/me`.
    let (code1, state1) = mock.issue_code_from_authorize_redirect(
        "x",
        location,
        "x-user-101",
        None,
        "Xavier One",
        Some("xavier1"),
    );
    let cb1_url = format!("/auth/v1/social/x/callback?code={code1}&state={state1}");
    let cb1 = harness
        .dispatch(SimpleMethod::GET, &cb1_url, None, None)
        .await
        .expect("x callback 1");
    assert_eq!(cb1.status, 302);
    assert_eq!(header_value(&cb1, "location"), Some("/dashboard"));
    let _cookie1 = extract_session_cookie(&cb1);

    // Replay rejected!
    let replay = harness
        .dispatch(SimpleMethod::GET, &cb1_url, None, None)
        .await;
    assert!(matches!(replay, Err(IdpError::BadRequest(_))));

    // 2. Second X user ALSO without email provisions cleanly (no UNIQUE email collision)
    // and legacy `/auth/v1/social/twitter/authorize` alias works!
    let auth2 = harness
        .dispatch(
            SimpleMethod::GET,
            "/auth/v1/social/twitter/authorize?return_to=%2Fsetup",
            None,
            None,
        )
        .await
        .expect("twitter alias authorize");
    assert_eq!(auth2.status, 302);
    let loc2 = header_value(&auth2, "location").expect("loc2");
    let (code2, state2) = mock.issue_code_from_authorize_redirect(
        "x",
        loc2,
        "x-user-202",
        None,
        "Xavier Two",
        Some("xavier2"),
    );
    let cb2 = harness
        .dispatch(
            SimpleMethod::GET,
            &format!("/auth/v1/social/x/callback?code={code2}&state={state2}"),
            None,
            None,
        )
        .await
        .expect("x callback 2");
    assert_eq!(cb2.status, 302);
    assert_eq!(header_value(&cb2, "location"), Some("/setup"));
    let _cookie2 = extract_session_cookie(&cb2);
}

#[valtron_test(threads = 4, timeout = 60000)]
async fn tenant_invitation_activation_via_google_facebook_and_x_uses_real_identity_provider() {
    let harness = TestHarness::new(105).await;
    let mock = MockOAuthServer::start(harness.ctx.clone());
    harness.seed_all_three(&mock).await;

    // 1. Register & claim SuperAdmin, create tenant `acme`, appoint owner.
    let reg_owner = harness
        .dispatch(
            SimpleMethod::POST,
            "/auth/v1/dev/register",
            Some(&json!({
                "email": "owner@platform.test",
                "password": STRONG_PASS,
                "preferred_username": "owner",
            })),
            None,
        )
        .await
        .expect("register owner");
    let owner_id = reg_owner.body["id"].as_str().expect("owner id").to_string();
    let login_owner = harness
        .dispatch(
            SimpleMethod::POST,
            "/auth/v1/oidc/authorize",
            Some(&json!({
                "email": "owner@platform.test",
                "password": STRONG_PASS,
            })),
            None,
        )
        .await
        .expect("login owner");
    let owner_cookie = extract_session_cookie(&login_owner);

    harness
        .dispatch(
            SimpleMethod::POST,
            "/auth/v1/platform/ownership/start",
            Some(&json!({ "secret": SETUP_SECRET })),
            Some(&owner_cookie),
        )
        .await
        .expect("ownership start");
    let setup_token =
        extract_line_value(&harness.email_sender, "Platform setup verification token: ")
            .expect("setup token");
    harness
        .dispatch(
            SimpleMethod::POST,
            "/auth/v1/platform/ownership/claim",
            Some(&json!({ "token": setup_token })),
            Some(&owner_cookie),
        )
        .await
        .expect("ownership claim");

    harness
        .dispatch(
            SimpleMethod::POST,
            "/auth/v1/tenants",
            Some(&json!({ "id": "acme", "subdomain": "acme", "name": "Acme Corp" })),
            Some(&owner_cookie),
        )
        .await
        .expect("create tenant");
    harness
        .dispatch(
            SimpleMethod::POST,
            "/auth/v1/tenants/acme/owner",
            Some(&json!({ "account_id": owner_id })),
            Some(&owner_cookie),
        )
        .await
        .expect("appoint owner");

    // 2. Invite & activate one member per provider: google, facebook, x!
    for (provider, email, subject, name) in [
        (
            "google",
            "g.member@acme.test",
            "google-inv-1",
            "Gabe Google",
        ),
        (
            "facebook",
            "fb.member@acme.test",
            "fb-inv-2",
            "Faye Facebook",
        ),
        ("x", "x.member@acme.test", "x-inv-3", "Xander X"),
    ] {
        let invited = harness
            .dispatch(
                SimpleMethod::POST,
                "/auth/v1/tenants/acme/invitations",
                Some(&json!({ "email": email, "role": "ordinary_member" })),
                Some(&owner_cookie),
            )
            .await
            .expect("invite member");
        let invitation_id = invited.body["id"].as_str().expect("inv id").to_string();
        let proof = extract_line_value(&harness.email_sender, "Mailbox proof: ").expect("proof");

        let accepted = harness
            .dispatch(
                SimpleMethod::POST,
                "/auth/v1/tenants/acme/invitations/accept",
                Some(&json!({ "invitation_id": invitation_id, "proof": proof })),
                None,
            )
            .await
            .expect("accept invitation");
        assert_eq!(accepted.body["account_state"], "inactive");
        let account_id = accepted.body["account_id"]
            .as_str()
            .expect("account id")
            .to_string();

        // Forged auth code MUST be rejected by real UpstreamIdentityProvider!
        let forged = harness
            .dispatch(
                SimpleMethod::POST,
                "/auth/v1/tenants/acme/invitations/activate",
                Some(&json!({
                    "account_id": account_id,
                    "provider": provider,
                    "auth_code": "forged-invalid-code",
                })),
                None,
            )
            .await;
        assert!(
            matches!(forged, Err(IdpError::Forbidden(_))),
            "{provider} forged code must be denied"
        );

        // Run real authorize step to generate PKCE + state + nonce in PendingSignInStore.
        let auth = harness
            .dispatch(
                SimpleMethod::GET,
                &format!("/auth/v1/social/{provider}/authorize?return_to=%2Fdashboard"),
                None,
                None,
            )
            .await
            .expect("social authorize");
        let location = header_value(&auth, "location").expect("authorize location");
        let (auth_code, state) = mock.issue_code_from_authorize_redirect(
            provider,
            location,
            subject,
            Some(email),
            name,
            Some("member"),
        );

        // Activate via real UpstreamIdentityProvider using state + auth_code!
        let activated = harness
            .dispatch(
                SimpleMethod::POST,
                "/auth/v1/tenants/acme/invitations/activate",
                Some(&json!({
                    "account_id": account_id,
                    "provider": provider,
                    "auth_code": auth_code,
                    "state": state,
                })),
                None,
            )
            .await
            .expect("activate invitation via social provider");
        assert_eq!(activated.status, 200);
        assert_eq!(activated.body["account_state"], "active");
    }

    // 3. Verify all three members are active and list their real linked methods!
    let members = harness
        .dispatch(
            SimpleMethod::GET,
            "/auth/v1/tenants/acme/members",
            None,
            Some(&owner_cookie),
        )
        .await
        .expect("list members");
    assert_eq!(members.status, 200);
    let list = members.body["members"].as_array().expect("members array");
    for (email, expected_method) in [
        ("g.member@acme.test", "google"),
        ("fb.member@acme.test", "facebook"),
        ("x.member@acme.test", "x"),
    ] {
        let entry = list
            .iter()
            .find(|m| m["email"] == email)
            .unwrap_or_else(|| panic!("missing member {email}"));
        assert_eq!(entry["state"], "active");
        assert_eq!(entry["linked_methods"], json!([expected_method]));
    }
}

#[valtron_test(threads = 4, timeout = 60000)]
async fn magic_link_verify_get_query_param_authenticates_and_rejects_replay() {
    let harness = TestHarness::new(106).await;

    let reg = harness
        .dispatch(
            SimpleMethod::POST,
            "/auth/v1/dev/register",
            Some(&json!({
                "email": "magic.get@example.test",
                "password": STRONG_PASS,
            })),
            None,
        )
        .await
        .expect("register");
    assert_eq!(reg.status, 200);

    let req_ml = harness
        .dispatch(
            SimpleMethod::POST,
            "/auth/v1/magic-link/request",
            Some(&json!({ "email": "magic.get@example.test" })),
            None,
        )
        .await
        .expect("request magic link");
    assert_eq!(req_ml.status, 202);

    let mail = harness.email_sender.last().expect("magic link email");
    let body = mail.message.text.as_deref().expect("email text");
    let token = body
        .split("token=")
        .nth(1)
        .and_then(|s| s.split_whitespace().next())
        .expect("token in magic link email")
        .to_string();

    // GET /auth/v1/magic-link/verify?token=<valid> authenticates and sets session cookie!
    let verify_path = format!(
        "/auth/v1/magic-link/verify?token={}",
        urlencoding::encode(&token)
    );
    let verified = harness
        .dispatch(SimpleMethod::GET, &verify_path, None, None)
        .await
        .expect("GET magic link verify");
    assert_eq!(verified.status, 202);
    assert_eq!(verified.body["status"], "authenticated");
    let cookie = extract_session_cookie(&verified);
    assert!(cookie.starts_with("session_token="));

    // Replaying the same GET magic link token fails closed.
    let replay = harness
        .dispatch(SimpleMethod::GET, &verify_path, None, None)
        .await;
    assert!(matches!(replay, Err(IdpError::Unauthorized(_))));
}

fn extract_line_value(sender: &MemoryEmailSender, prefix: &str) -> Option<String> {
    let mail = sender.last()?;
    let body = mail.message.text.as_deref()?;
    for line in body.lines() {
        if let Some(val) = line.strip_prefix(prefix) {
            return Some(val.trim().to_string());
        }
    }
    None
}
