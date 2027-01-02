//! Wave 2 integration tests: passwordless email login (magic link and email
//! one-time password), password reset delivery, pure-Rust `WebAuthn` service,
//! mounted provider administration routes, `ProvisioningService` social
//! callback linking, and `oauth_clients.allowed_audiences` persistence.

use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine as _;
use foundation_auth::server::models::provider::{ProviderMapping, ProviderType, UpstreamProvider};
use foundation_auth::server::services::{
    create_client_record, AuditOutcome, AuditSink, MemoryAuditSink, ProviderCrypto, ProviderService,
};
use foundation_auth::server::storage::{self, HandlerStorage};
use foundation_auth::server::{IdpConfig, IdpServer};
use foundation_auth::webauthn::StoredCredential;
use foundation_compact::time;
use foundation_context::{Clock, Ctx};
use foundation_core::valtron::{valtron_test, BlockingFutureExt, SimulatedClock};
use foundation_db::{DataValue, MemoryStorage, QueryStore};
use foundation_email::{EmailError, EmailSender, MemoryEmailSender};
use foundation_http::native::server::{HttpServer, KeepAliveConfig, ServerConfig};
use foundation_http::{ShutdownSignal, SimpleMethod};
use foundation_netio::shared::client::body_reader::try_collect_bytes;
use foundation_netio::shared::http::{SendSafeBody, SimpleHeader, SimpleHeaders};
use foundation_netio::{DynNetClient, HttpClientBuilder, PreparedRequestBuilder};
use futures_lite::StreamExt;
use p256::ecdsa::signature::Signer as _;
use p256::ecdsa::{Signature as P256Signature, SigningKey as P256SigningKey};
use serde_cbor::Value as CborValue;
use sha2::{Digest, Sha256};

const PASSWORD: &str = "ValidPass123!";
const ISSUER: &str = "https://auth.example.com";
const RP_ID: &str = "auth.example.com";
const FLAG_UP: u8 = 0x01;
const FLAG_UV: u8 = 0x04;
const FLAG_AT: u8 = 0x40;

struct Wave2Harness {
    addr: std::net::SocketAddr,
    client: DynNetClient,
    storage: Arc<HandlerStorage<MemoryStorage>>,
    config: Arc<IdpConfig>,
    ctx: Ctx,
    clock: Arc<SimulatedClock>,
    audit: Arc<MemoryAuditSink>,
    email: Option<Arc<MemoryEmailSender>>,
    provider_service: Option<Arc<ProviderService<dyn QueryStore>>>,
    shutdown: Arc<ShutdownSignal>,
    handle: Option<thread::JoinHandle<()>>,
}

impl Drop for Wave2Harness {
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

fn new_sim_ctx() -> (Ctx, Arc<SimulatedClock>) {
    let clock = Arc::new(SimulatedClock::new(Duration::ZERO));
    clock.advance_wall(Duration::from_secs(1_700_000_000));
    let ctx = Ctx::fixed(Arc::clone(&clock) as Arc<dyn Clock>);
    ctx.store(foundation_testing::dst::simulated_env(&ctx, 42));
    (ctx, clock)
}

fn make_storage(ctx: Ctx) -> Arc<HandlerStorage<MemoryStorage>> {
    let dir = tempfile::tempdir().expect("tempdir");
    let db_path = dir.path().join("wave2.db");
    let provider = crate::integration::turso_provider(db_path.to_str().unwrap().to_string());
    std::mem::forget(dir);
    let query_store: Arc<dyn QueryStore> = Arc::new(provider);
    Arc::new(HandlerStorage::new(query_store, MemoryStorage::new(), ctx))
}

fn start_harness(
    configure: impl FnOnce(IdpConfig) -> IdpConfig,
    with_email: bool,
    with_provider_service: bool,
) -> Wave2Harness {
    let (ctx, clock) = new_sim_ctx();
    let storage = make_storage(ctx.clone());
    crate::integration::tos_login_gate::enable_all_methods_and_open_registration(
        &storage.query_store,
        &ctx,
    );
    let config = configure(
        IdpConfig::new(ISSUER.into(), &ctx)
            .expect("config")
            .with_dev_mode(true),
    );
    let config_arc = Arc::new(
        IdpConfig::new(config.issuer_url.clone(), &ctx)
            .expect("config copy")
            .with_signing_key(
                foundation_auth::shared::jwt::JwtSigningKey::from_pem(
                    &config.signing_key.to_pem().expect("pem"),
                )
                .expect("from_pem"),
            )
            .with_dev_mode(config.dev_mode)
            .with_require_pkce(config.require_pkce),
    );

    let audit = Arc::new(MemoryAuditSink::new());
    let mut idp = IdpServer::new(config, Arc::clone(&storage), ctx.clone())
        .with_social_login_enabled(true)
        .with_audit_sink(Arc::clone(&audit) as Arc<dyn AuditSink>);

    let email = if with_email {
        let sender = Arc::new(MemoryEmailSender::new());
        idp = idp.with_email_sender(Arc::clone(&sender) as Arc<dyn EmailSender>);
        Some(sender)
    } else {
        None
    };

    let provider_service = if with_provider_service {
        let crypto = ProviderCrypto::from_key_bytes([9u8; 32], "k-bytes-1");
        let svc: Arc<ProviderService<dyn QueryStore>> = Arc::new(ProviderService::new(
            Arc::clone(&storage.query_store),
            crypto,
            ctx.clone(),
        ));
        idp = idp.with_provider_service(Arc::clone(&svc));
        Some(svc)
    } else {
        None
    };

    let shutdown = Arc::new(ShutdownSignal::new());
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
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

    Wave2Harness {
        addr,
        client,
        storage,
        config: config_arc,
        ctx,
        clock,
        audit,
        email,
        provider_service,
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

impl Wave2Harness {
    fn request(
        &self,
        method: SimpleMethod,
        path: &str,
        body: Option<&serde_json::Value>,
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

    fn raw_get(&self, path_and_query: &str) -> (u16, Vec<(String, String)>, String) {
        let mut stream = TcpStream::connect(self.addr).expect("connect");
        stream
            .set_read_timeout(Some(Duration::from_secs(10)))
            .expect("timeout");
        write!(
            stream,
            "GET {path_and_query} HTTP/1.1\r\nHost: testserver\r\nConnection: close\r\n\r\n"
        )
        .expect("write");
        let mut text = String::new();
        stream.read_to_string(&mut text).ok();
        let (head, body) = text.split_once("\r\n\r\n").unwrap_or((&text, ""));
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
        (status, headers, body.to_string())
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
                    "iss": self.config.issuer_url,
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
}

fn extract_query_token(text: &str, key: &str) -> String {
    let needle = format!("{key}=");
    let start = text.find(&needle).expect("token marker in email text") + needle.len();
    let rest = &text[start..];
    let end = rest
        .find(|c: char| c.is_whitespace() || c == '&' || c == '"' || c == '<')
        .unwrap_or(rest.len());
    urlencoding::decode(&rest[..end])
        .expect("decode token")
        .into_owned()
}

fn extract_otp_code(text: &str) -> String {
    let needle = "Your verification code is: ";
    let start = text.find(needle).expect("otp marker") + needle.len();
    text[start..]
        .chars()
        .take_while(char::is_ascii_digit)
        .collect()
}

fn sha256(data: &[u8]) -> [u8; 32] {
    let digest = Sha256::digest(data);
    let mut out = [0u8; 32];
    out.copy_from_slice(&digest);
    out
}

fn cose_es256_key(signing_key: &P256SigningKey) -> Vec<u8> {
    let point = signing_key.verifying_key().to_sec1_point(false);
    let bytes = point.as_bytes();
    let mut map = BTreeMap::new();
    map.insert(CborValue::Integer(1), CborValue::Integer(2));
    map.insert(CborValue::Integer(3), CborValue::Integer(-7));
    map.insert(CborValue::Integer(-1), CborValue::Integer(1));
    map.insert(
        CborValue::Integer(-2),
        CborValue::Bytes(bytes[1..33].to_vec()),
    );
    map.insert(
        CborValue::Integer(-3),
        CborValue::Bytes(bytes[33..65].to_vec()),
    );
    serde_cbor::to_vec(&CborValue::Map(map)).expect("cose key")
}

fn build_attestation(rp_id: &str, cred_id: &[u8], signing_key: &P256SigningKey) -> Vec<u8> {
    let mut auth_data = Vec::new();
    auth_data.extend_from_slice(&sha256(rp_id.as_bytes()));
    auth_data.push(FLAG_UP | FLAG_UV | FLAG_AT);
    auth_data.extend_from_slice(&0u32.to_be_bytes());
    auth_data.extend_from_slice(&[0xAB; 16]);
    let len = u16::try_from(cred_id.len()).expect("len fits");
    auth_data.extend_from_slice(&len.to_be_bytes());
    auth_data.extend_from_slice(cred_id);
    auth_data.extend_from_slice(&cose_es256_key(signing_key));

    let mut map = BTreeMap::new();
    map.insert(
        CborValue::Text("fmt".to_string()),
        CborValue::Text("none".to_string()),
    );
    map.insert(
        CborValue::Text("attStmt".to_string()),
        CborValue::Map(BTreeMap::new()),
    );
    map.insert(
        CborValue::Text("authData".to_string()),
        CborValue::Bytes(auth_data),
    );
    serde_cbor::to_vec(&CborValue::Map(map)).expect("attestation")
}

fn build_es256_assertion_payload(
    signing_key: &P256SigningKey,
    cred_id: &[u8],
    challenge: &str,
    origin: &str,
    rp_id: &str,
    sign_count: u32,
) -> serde_json::Value {
    let client_data = serde_json::to_vec(&serde_json::json!({
        "type": "webauthn.get",
        "challenge": challenge,
        "origin": origin,
    }))
    .expect("clientDataJSON");
    let mut auth_data = Vec::with_capacity(37);
    auth_data.extend_from_slice(&sha256(rp_id.as_bytes()));
    auth_data.push(FLAG_UP | FLAG_UV);
    auth_data.extend_from_slice(&sign_count.to_be_bytes());

    let mut signed = Vec::with_capacity(auth_data.len() + 32);
    signed.extend_from_slice(&auth_data);
    signed.extend_from_slice(&sha256(&client_data));
    let signature: P256Signature = signing_key.sign(&signed);
    let id_b64 = URL_SAFE_NO_PAD.encode(cred_id);

    serde_json::json!({
        "id": id_b64,
        "rawId": id_b64,
        "type": "public-key",
        "response": {
            "clientDataJSON": URL_SAFE_NO_PAD.encode(&client_data),
            "authenticatorData": URL_SAFE_NO_PAD.encode(&auth_data),
            "signature": URL_SAFE_NO_PAD.encode(signature.to_der().as_bytes()),
        }
    })
}

// ── 1. Magic Link Flow ───────────────────────────────────────────────────────

#[valtron_test(threads = 8, timeout = 60000)]
fn wave2_magic_link_full_flow_replay_expiry_and_disabled_user() {
    // Without an EmailSender configured, magic link request returns 503.
    let no_email = start_harness(|c| c, false, false);
    let missing_resp = no_email.request(
        SimpleMethod::POST,
        "/auth/v1/magic-link/request",
        Some(&serde_json::json!({ "email": "nobody@example.com" })),
        &[],
    );
    assert_eq!(missing_resp.status, 503, "{}", missing_resp.body);
    drop(no_email);

    let h = start_harness(
        |c| {
            c.with_email_from("auth@example.com")
                .with_magic_link_ttl_seconds(600)
                .with_magic_link_base_url("https://app.example.com")
        },
        true,
        false,
    );
    let email = h.email.as_ref().expect("memory email");
    let user_id = h.register("magic@example.com");

    // Unknown email returns 202 and sends nothing (prevents enumeration).
    let unknown = h.request(
        SimpleMethod::POST,
        "/auth/v1/magic-link/request",
        Some(&serde_json::json!({ "email": "unknown@example.com" })),
        &[],
    );
    assert_eq!(unknown.status, 202, "{}", unknown.body);
    assert!(email.is_empty());

    // Active user receives magic link email.
    let req = h.request(
        SimpleMethod::POST,
        "/auth/v1/magic-link/request",
        Some(&serde_json::json!({ "email": "magic@example.com" })),
        &[],
    );
    assert_eq!(req.status, 202, "{}", req.body);
    assert_eq!(email.len(), 1);
    let sent = email.last().expect("sent magic link");
    assert_eq!(sent.message.from.email, "auth@example.com");
    let body_text = sent.message.text.as_deref().expect("text body");
    assert!(body_text.contains("https://app.example.com/auth/v1/magic-link/verify?token="));
    let token = extract_query_token(body_text, "token");

    // Verify stored token in DB is a SHA-256 hex digest, never plaintext.
    let store = Arc::clone(&h.storage.query_store);
    let raw_token_clone = token.clone();
    async move {
        let mut rows = store
            .query(
                "SELECT token FROM magic_links WHERE email = ?",
                &[DataValue::Text("magic@example.com".into())],
            )
            .await
            .expect("query magic_links");
        let row = rows.next().await.expect("row").expect("row ok");
        let stored_token: String = row.get_by_name("token").expect("token col");
        assert_ne!(stored_token, raw_token_clone);
        assert_eq!(stored_token.len(), 64);
    }
    .block();

    // Verify succeeds and returns working session cookie.
    let verify = h.request(
        SimpleMethod::POST,
        "/auth/v1/magic-link/verify",
        Some(&serde_json::json!({ "token": token })),
        &[],
    );
    assert_eq!(verify.status, 202, "{}", verify.body);
    let cookie = verify.session_cookie().expect("session cookie");
    let profile = h.request(
        SimpleMethod::GET,
        &format!("/auth/v1/users/{user_id}"),
        None,
        &[("Cookie", &cookie)],
    );
    assert_eq!(profile.status, 200, "{}", profile.body);
    assert_eq!(profile.body["email"], "magic@example.com");

    // Replay of the same token fails.
    let replay = h.request(
        SimpleMethod::POST,
        "/auth/v1/magic-link/verify",
        Some(&serde_json::json!({ "token": token })),
        &[],
    );
    assert_eq!(replay.status, 401, "{}", replay.body);

    // Expired magic link fails when simulated clock advances past TTL.
    let req2 = h.request(
        SimpleMethod::POST,
        "/auth/v1/magic-link/request",
        Some(&serde_json::json!({ "email": "magic@example.com" })),
        &[],
    );
    assert_eq!(req2.status, 202);
    let token2 = extract_query_token(
        email
            .last()
            .expect("second email")
            .message
            .text
            .as_deref()
            .unwrap(),
        "token",
    );
    h.clock.advance_wall(Duration::from_secs(601));
    let expired = h.request(
        SimpleMethod::POST,
        "/auth/v1/magic-link/verify",
        Some(&serde_json::json!({ "token": token2 })),
        &[],
    );
    assert_eq!(expired.status, 401, "{}", expired.body);

    // Disabled user cannot complete magic link verification.
    let req3 = h.request(
        SimpleMethod::POST,
        "/auth/v1/magic-link/request",
        Some(&serde_json::json!({ "email": "magic@example.com" })),
        &[],
    );
    assert_eq!(req3.status, 202);
    let token3 = extract_query_token(
        email
            .last()
            .expect("third email")
            .message
            .text
            .as_deref()
            .unwrap(),
        "token",
    );
    h.disable_user(&user_id);
    let disabled = h.request(
        SimpleMethod::POST,
        "/auth/v1/magic-link/verify",
        Some(&serde_json::json!({ "token": token3 })),
        &[],
    );
    assert_eq!(disabled.status, 401, "{}", disabled.body);

    // Email provider failure returns 503.
    let active_id = h.register("magic2@example.com");
    assert_ne!(active_id, "");
    email.fail_next(EmailError::ProviderRejected {
        status: 502,
        body: "upstream failure".into(),
    });
    let failed = h.request(
        SimpleMethod::POST,
        "/auth/v1/magic-link/request",
        Some(&serde_json::json!({ "email": "magic2@example.com" })),
        &[],
    );
    assert_eq!(failed.status, 503, "{}", failed.body);
}

// ── 2. Email OTP Flow ────────────────────────────────────────────────────────

#[valtron_test(threads = 8, timeout = 60000)]
fn wave2_email_otp_full_flow_attempts_lockout_and_replay() {
    let h = start_harness(
        |c| {
            c.with_email_otp_ttl_seconds(600)
                .with_email_otp_max_attempts(3)
                .with_email_otp_length(6)
        },
        true,
        false,
    );
    let email = h.email.as_ref().expect("memory email");
    let user_id = h.register("otp@example.com");

    let req = h.request(
        SimpleMethod::POST,
        "/auth/v1/email-otp/request",
        Some(&serde_json::json!({ "email": "otp@example.com" })),
        &[],
    );
    assert_eq!(req.status, 202, "{}", req.body);
    let sent = email.last().expect("sent otp");
    assert_eq!(sent.message.from.email, "noreply@auth.example.com");
    let code = extract_otp_code(sent.message.text.as_deref().expect("text"));
    assert_eq!(code.len(), 6);
    assert!(code.chars().all(|c| c.is_ascii_digit()));

    // Verify stored OTP in DB is hashed, never plaintext.
    let store = Arc::clone(&h.storage.query_store);
    let code_clone = code.clone();
    async move {
        let mut rows = store
            .query(
                "SELECT otp FROM email_otps WHERE email = ?",
                &[DataValue::Text("otp@example.com".into())],
            )
            .await
            .expect("query email_otps");
        let row = rows.next().await.expect("row").expect("row ok");
        let stored_otp: String = row.get_by_name("otp").expect("otp col");
        assert_ne!(stored_otp, code_clone);
        assert_eq!(stored_otp.len(), 64);
    }
    .block();

    // Two wrong attempts return 401; third hits max_attempts (3) and locks out with 429.
    let wrong = if code == "000000" { "111111" } else { "000000" };
    let w1 = h.request(
        SimpleMethod::POST,
        "/auth/v1/email-otp/verify",
        Some(&serde_json::json!({ "email": "otp@example.com", "code": wrong })),
        &[],
    );
    assert_eq!(w1.status, 401, "{}", w1.body);
    let w2 = h.request(
        SimpleMethod::POST,
        "/auth/v1/email-otp/verify",
        Some(&serde_json::json!({ "email": "otp@example.com", "code": wrong })),
        &[],
    );
    assert_eq!(w2.status, 401, "{}", w2.body);
    let w3 = h.request(
        SimpleMethod::POST,
        "/auth/v1/email-otp/verify",
        Some(&serde_json::json!({ "email": "otp@example.com", "code": wrong })),
        &[],
    );
    assert_eq!(w3.status, 429, "{}", w3.body);

    // Even the real code is rejected after lockout.
    let locked = h.request(
        SimpleMethod::POST,
        "/auth/v1/email-otp/verify",
        Some(&serde_json::json!({ "email": "otp@example.com", "code": code })),
        &[],
    );
    assert_eq!(locked.status, 429, "{}", locked.body);

    // Request a fresh OTP, verify with valid code, confirm session works, then replay fails.
    let req2 = h.request(
        SimpleMethod::POST,
        "/auth/v1/email-otp/request",
        Some(&serde_json::json!({ "email": "otp@example.com" })),
        &[],
    );
    assert_eq!(req2.status, 202);
    let code2 = extract_otp_code(
        email
            .last()
            .expect("second otp")
            .message
            .text
            .as_deref()
            .unwrap(),
    );

    let ok = h.request(
        SimpleMethod::POST,
        "/auth/v1/email-otp/verify",
        Some(&serde_json::json!({ "email": "otp@example.com", "code": code2 })),
        &[],
    );
    assert_eq!(ok.status, 202, "{}", ok.body);
    let cookie = ok.session_cookie().expect("session cookie");
    let me = h.request(
        SimpleMethod::GET,
        &format!("/auth/v1/users/{user_id}"),
        None,
        &[("Cookie", &cookie)],
    );
    assert_eq!(me.status, 200, "{}", me.body);

    // Replay of the consumed OTP fails.
    let replay = h.request(
        SimpleMethod::POST,
        "/auth/v1/email-otp/verify",
        Some(&serde_json::json!({ "email": "otp@example.com", "code": code2 })),
        &[],
    );
    assert_eq!(replay.status, 401, "{}", replay.body);
}

// ── 3. Password Reset Email Delivery ─────────────────────────────────────────

#[valtron_test(threads = 8, timeout = 60000)]
fn wave2_password_reset_delivers_email_and_handles_failure() {
    let h = start_harness(|c| c.with_email_from("security@example.com"), true, false);
    let email = h.email.as_ref().expect("memory email");
    let user_id = h.register("reset@example.com");

    let req = h.request(
        SimpleMethod::POST,
        "/auth/v1/users/request_reset",
        Some(&serde_json::json!({ "email": "reset@example.com" })),
        &[],
    );
    assert_eq!(req.status, 202, "{}", req.body);
    assert_eq!(email.len(), 1);
    let sent = email.last().expect("reset email");
    assert_eq!(sent.message.from.email, "security@example.com");
    assert_eq!(sent.message.to[0].email, "reset@example.com");
    let reset_code = extract_query_token(sent.message.text.as_deref().unwrap(), "code");

    // Complete password reset with the emailed code.
    let new_pw = "BrandNewPass456!";
    let set = h.request(
        SimpleMethod::PUT,
        &format!("/auth/v1/users/{user_id}/reset"),
        Some(&serde_json::json!({ "code": reset_code, "password": new_pw })),
        &[],
    );
    assert_eq!(set.status, 200, "{}", set.body);
    let login = h.login("reset@example.com", new_pw);
    assert_eq!(login.status, 202, "{}", login.body);

    // Provider delivery error returns 503.
    email.fail_next(EmailError::ProviderRejected {
        status: 500,
        body: "smtp down".into(),
    });
    let fail = h.request(
        SimpleMethod::POST,
        "/auth/v1/users/request_reset",
        Some(&serde_json::json!({ "email": "reset@example.com" })),
        &[],
    );
    assert_eq!(fail.status, 503, "{}", fail.body);
}

// ── 4. WebAuthnService ES256 End-to-End Registration + Passkey Login ─────────

#[valtron_test(threads = 8, timeout = 60000)]
fn wave2_webauthn_service_es256_registration_and_passkey_login_round_trip() {
    let h = start_harness(|c| c, false, false);
    let user_id = h.register("passkey@example.com");
    let login = h.login("passkey@example.com", PASSWORD);
    assert_eq!(login.status, 202);
    let cookie = login.session_cookie().expect("session cookie");

    // Start registration.
    let reg_start = h.request(
        SimpleMethod::POST,
        "/auth/v1/webauthn/register/start",
        Some(&serde_json::json!({
            "user_id": user_id,
            "email": "passkey@example.com",
        })),
        &[("Cookie", &cookie)],
    );
    assert_eq!(reg_start.status, 200, "{}", reg_start.body);
    let reg_session = reg_start.body["session"].as_str().expect("reg session");
    let reg_challenge = reg_start.body["publicKey"]["challenge"]
        .as_str()
        .expect("reg challenge");
    assert_eq!(reg_start.body["publicKey"]["rp"]["id"], RP_ID);

    // Build real ES256 registration response.
    let signing_key = P256SigningKey::from_bytes((&[0x42u8; 32]).into()).expect("p256 key");
    let cred_id = b"es256-wave2-cred-001";
    let client_data = serde_json::to_vec(&serde_json::json!({
        "type": "webauthn.create",
        "challenge": reg_challenge,
        "origin": ISSUER,
    }))
    .expect("clientDataJSON");
    let attestation = build_attestation(RP_ID, cred_id, &signing_key);
    let id_b64 = URL_SAFE_NO_PAD.encode(cred_id);

    let reg_finish = h.request(
        SimpleMethod::POST,
        "/auth/v1/webauthn/register/finish",
        Some(&serde_json::json!({
            "session": reg_session,
            "name": "MacBook Touch ID",
            "response": {
                "id": id_b64,
                "rawId": id_b64,
                "type": "public-key",
                "response": {
                    "clientDataJSON": URL_SAFE_NO_PAD.encode(&client_data),
                    "attestationObject": URL_SAFE_NO_PAD.encode(&attestation),
                }
            }
        })),
        &[("Cookie", &cookie)],
    );
    assert_eq!(reg_finish.status, 200, "{}", reg_finish.body);
    let passkey_id = reg_finish.body["id"]
        .as_str()
        .expect("passkey id")
        .to_string();

    // Verify StoredCredential CBOR was persisted in passkeys.credential_public_key.
    let store = Arc::clone(&h.storage.query_store);
    let pk_id_clone = passkey_id.clone();
    async move {
        let pk = storage::find_passkey_by_id(store.as_ref(), &pk_id_clone)
            .await
            .expect("find passkey")
            .expect("passkey exists");
        let stored: StoredCredential =
            serde_cbor::from_slice(&pk.credential_public_key).expect("StoredCredential cbor");
        assert_eq!(stored.credential_id, cred_id);
        assert_eq!(pk.counter, 0);
    }
    .block();

    // Start passkey-only login.
    let auth_start = h.request(
        SimpleMethod::POST,
        "/auth/v1/passkey/login/start",
        Some(&serde_json::json!({ "email": "passkey@example.com" })),
        &[],
    );
    assert_eq!(auth_start.status, 200, "{}", auth_start.body);
    let auth_session = auth_start.body["session"].as_str().expect("auth session");
    let auth_challenge = auth_start.body["publicKey"]["challenge"]
        .as_str()
        .expect("auth challenge");

    let assertion =
        build_es256_assertion_payload(&signing_key, cred_id, auth_challenge, ISSUER, RP_ID, 1);
    let auth_finish = h.request(
        SimpleMethod::POST,
        "/auth/v1/passkey/login/finish",
        Some(&serde_json::json!({
            "session": auth_session,
            "response": assertion,
        })),
        &[],
    );
    assert_eq!(auth_finish.status, 202, "{}", auth_finish.body);
    let passkey_cookie = auth_finish
        .session_cookie()
        .expect("passkey session cookie");

    // Passkey session works on authenticated route.
    let me = h.request(
        SimpleMethod::GET,
        &format!("/auth/v1/users/{user_id}"),
        None,
        &[("Cookie", &passkey_cookie)],
    );
    assert_eq!(me.status, 200, "{}", me.body);

    // Counter updated to 1 in database.
    let store = Arc::clone(&h.storage.query_store);
    let pk_id_clone = passkey_id;
    async move {
        let pk = storage::find_passkey_by_id(store.as_ref(), &pk_id_clone)
            .await
            .expect("find passkey")
            .expect("passkey exists");
        assert_eq!(pk.counter, 1);
    }
    .block();

    // Replay with non-increasing sign_count (1 <= 1) is rejected.
    let replay_start = h.request(
        SimpleMethod::POST,
        "/auth/v1/passkey/login/start",
        Some(&serde_json::json!({ "email": "passkey@example.com" })),
        &[],
    );
    assert_eq!(replay_start.status, 200);
    let replay_assertion = build_es256_assertion_payload(
        &signing_key,
        cred_id,
        replay_start.body["publicKey"]["challenge"]
            .as_str()
            .unwrap(),
        ISSUER,
        RP_ID,
        1,
    );
    let replay_finish = h.request(
        SimpleMethod::POST,
        "/auth/v1/passkey/login/finish",
        Some(&serde_json::json!({
            "session": replay_start.body["session"].as_str().unwrap(),
            "response": replay_assertion,
        })),
        &[],
    );
    assert_eq!(replay_finish.status, 500, "{}", replay_finish.body);
}

// ── 5. Mounted provider_admin Routes & Policy Enforcement ────────────────────

#[valtron_test(threads = 8, timeout = 60000)]
fn wave2_provider_admin_routes_enforce_admin_cookie_policy_and_audit() {
    // Missing provider_service returns 503 for an authenticated admin.
    let no_svc = start_harness(|c| c, false, false);
    let admin_id = no_svc.register("admin0@example.com");
    no_svc.make_admin(&admin_id);
    let admin_cookie = no_svc
        .login("admin0@example.com", PASSWORD)
        .session_cookie()
        .expect("admin cookie");
    let unavailable = no_svc.request(
        SimpleMethod::GET,
        "/auth/v1/admin/providers",
        None,
        &[("Cookie", &admin_cookie)],
    );
    assert_eq!(unavailable.status, 503, "{}", unavailable.body);
    drop(no_svc);

    // Configured provider_service enforces Admin { allow_bearer: false } and audits mutations.
    let h = start_harness(|c| c, false, true);
    let admin_id = h.register("admin@example.com");
    h.make_admin(&admin_id);
    let _user_id = h.register("user@example.com");

    let admin_cookie = h
        .login("admin@example.com", PASSWORD)
        .session_cookie()
        .expect("admin cookie");
    let user_cookie = h
        .login("user@example.com", PASSWORD)
        .session_cookie()
        .expect("user cookie");
    let admin_bearer = h.mint_bearer(&admin_id, "admin@example.com", "openid profile", "cli");
    let auth_header = format!("Bearer {admin_bearer}");

    // Unauthenticated -> 401.
    let r_unauth = h.request(SimpleMethod::GET, "/auth/v1/admin/providers", None, &[]);
    assert_eq!(r_unauth.status, 401, "{}", r_unauth.body);

    // Non-admin cookie -> 403.
    let r_non_admin = h.request(
        SimpleMethod::GET,
        "/auth/v1/admin/providers",
        None,
        &[("Cookie", &user_cookie)],
    );
    assert_eq!(r_non_admin.status, 403, "{}", r_non_admin.body);

    // Admin bearer token -> 403 (allow_bearer: false).
    let r_bearer = h.request(
        SimpleMethod::GET,
        "/auth/v1/admin/providers",
        None,
        &[("Authorization", &auth_header)],
    );
    assert_eq!(r_bearer.status, 403, "{}", r_bearer.body);

    // Admin cookie: create, list, get, update, set secret, delete.
    let create = h.request(
        SimpleMethod::POST,
        "/auth/v1/admin/providers",
        Some(&serde_json::json!({
            "id": "google",
            "name": "Google",
            "type": "oidc",
            "client_id": "google-client",
            "discovery_url": "https://accounts.google.com/.well-known/openid-configuration",
            "scopes": ["openid", "email"],
            "client_secret": "initial-secret",
        })),
        &[("Cookie", &admin_cookie)],
    );
    assert!(
        matches!(create.status, 200 | 201),
        "create failed: {} {}",
        create.status,
        create.body
    );
    assert_eq!(create.body["id"], "google");

    let list = h.request(
        SimpleMethod::GET,
        "/auth/v1/admin/providers",
        None,
        &[("Cookie", &admin_cookie)],
    );
    assert_eq!(list.status, 200, "{}", list.body);
    assert_eq!(list.body["providers"].as_array().unwrap().len(), 1);

    let get_one = h.request(
        SimpleMethod::GET,
        "/auth/v1/admin/providers/google",
        None,
        &[("Cookie", &admin_cookie)],
    );
    assert_eq!(get_one.status, 200, "{}", get_one.body);
    assert_eq!(get_one.body["name"], "Google");

    let update = h.request(
        SimpleMethod::PUT,
        "/auth/v1/admin/providers/google",
        Some(&serde_json::json!({
            "id": "google",
            "name": "Google Workspace",
            "type": "oidc",
            "client_id": "google-client",
            "discovery_url": "https://accounts.google.com/.well-known/openid-configuration",
            "scopes": ["openid", "email", "profile"],
        })),
        &[("Cookie", &admin_cookie)],
    );
    assert_eq!(update.status, 200, "{}", update.body);
    assert_eq!(update.body["name"], "Google Workspace");

    let rotate = h.request(
        SimpleMethod::PUT,
        "/auth/v1/admin/providers/google/secret",
        Some(&serde_json::json!({ "secret": "rotated-secret-99" })),
        &[("Cookie", &admin_cookie)],
    );
    assert_eq!(rotate.status, 200, "{}", rotate.body);

    let svc = Arc::clone(h.provider_service.as_ref().expect("provider service"));
    async move {
        let decrypted = svc.get_secret("google").await.expect("get_secret");
        assert_eq!(decrypted, "rotated-secret-99");
    }
    .block();

    let delete = h.request(
        SimpleMethod::DELETE,
        "/auth/v1/admin/providers/google",
        None,
        &[("Cookie", &admin_cookie)],
    );
    assert_eq!(delete.status, 200, "{}", delete.body);

    // Every mutating admin route wrote a succeeded audit record.
    let records = h.audit.records();
    for action in [
        "provider.create",
        "provider.update",
        "provider.set_secret",
        "provider.delete",
    ] {
        assert!(
            records
                .iter()
                .any(|r| r.action == action && r.outcome == AuditOutcome::Succeeded),
            "missing succeeded audit record for {action}: {records:?}"
        );
    }
}

// ── 6. social_callback via ProvisioningService + user_provider_links ─────────

#[valtron_test(threads = 8, timeout = 60000)]
fn wave2_social_callback_creates_and_reuses_user_provider_links() {
    // Minimal local HTTP stub for an OAuth2 upstream provider (/token and /userinfo).
    let upstream_listener = TcpListener::bind("127.0.0.1:0").expect("bind upstream");
    let upstream_addr = upstream_listener.local_addr().expect("upstream addr");
    let upstream_base = format!("http://127.0.0.1:{}", upstream_addr.port());
    let userinfo_calls = Arc::new(AtomicUsize::new(0));
    let userinfo_calls_bg = Arc::clone(&userinfo_calls);

    let upstream_handle = thread::spawn(move || {
        // Expect 4 requests total across 2 callback rounds (/token + /userinfo twice).
        for _ in 0..4 {
            let Ok((mut stream, _)) = upstream_listener.accept() else {
                break;
            };
            let mut buf = [0u8; 4096];
            let n = stream.read(&mut buf).unwrap_or(0);
            let req = String::from_utf8_lossy(&buf[..n]);
            let first_line = req.lines().next().unwrap_or("");
            let body = if first_line.contains("/token") {
                serde_json::json!({
                    "access_token": "mock-upstream-token",
                    "token_type": "Bearer",
                    "expires_in": 3600,
                })
                .to_string()
            } else {
                let call = userinfo_calls_bg.fetch_add(1, Ordering::SeqCst);
                // Return a different email on the second login with the same `sub`
                // to prove resolution comes from `user_provider_links`, not email lookup.
                let email = if call == 0 {
                    "linked-social@example.com"
                } else {
                    "changed-social@example.com"
                };
                serde_json::json!({
                    "sub": "upstream-sub-777",
                    "email": email,
                    "email_verified": true,
                    "name": "Social User",
                })
                .to_string()
            };
            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                body.len(),
                body
            );
            let _ = stream.write_all(response.as_bytes());
        }
    });

    let h = start_harness(|c| c.with_require_pkce(false), false, true);

    // Seed an OAuth2 provider and an app client.
    let provider_svc = Arc::clone(h.provider_service.as_ref().expect("provider service"));
    let upstream_base_clone = upstream_base.clone();
    async move {
        provider_svc
            .create(UpstreamProvider {
                id: "mock_social".into(),
                name: "Mock Social".into(),
                provider_type: ProviderType::Oauth2,
                client_id: "upstream-client".into(),
                client_secret_ciphertext: None,
                encryption_key_id: "k-bytes-1".into(),
                authorization_url: Some(format!("{upstream_base_clone}/authorize")),
                token_url: Some(format!("{upstream_base_clone}/token")),
                userinfo_url: Some(format!("{upstream_base_clone}/userinfo")),
                discovery_url: None,
                scopes: vec!["email".into()],
                is_active: true,
                mapping_config: ProviderMapping::default(),
                created_at: 0,
                updated_at: 0,
            })
            .await
            .expect("create provider");
    }
    .block();

    let (app_client, _) = create_client_record(
        "Social App",
        vec!["https://app.example/cb".into()],
        vec!["authorization_code".into()],
        vec!["openid".into(), "email".into()],
        false,
        &h.ctx,
    )
    .expect("create app client");
    let store = Arc::clone(&h.storage.query_store);
    let stored_client = app_client.clone();
    async move { storage::store_oauth_client(store.as_ref(), &stored_client).await }
        .block()
        .expect("store client");

    let run_social_flow = |state_label: &str| -> String {
        let auth_path = format!(
            "/idp/authorize?provider=mock_social&client_id={}&redirect_uri={}&state={state_label}",
            urlencoding::encode(&app_client.id),
            urlencoding::encode("https://app.example/cb"),
        );
        let (status, headers, _) = h.raw_get(&auth_path);
        assert_eq!(status, 302, "authorize redirect");
        let location = headers
            .iter()
            .find(|(k, _)| k == "location")
            .map(|(_, v)| v.as_str())
            .expect("location header");
        let upstream_state = extract_query_token(location, "state");

        let cb_path = format!(
            "/idp/callback?provider=mock_social&code=up-code-1&state={}",
            urlencoding::encode(&upstream_state)
        );
        let (cb_status, cb_headers, cb_body) = h.raw_get(&cb_path);
        assert_eq!(cb_status, 302, "callback redirect: {cb_body}");
        let cb_location = cb_headers
            .iter()
            .find(|(k, _)| k == "location")
            .map(|(_, v)| v.as_str())
            .expect("callback location");
        extract_query_token(cb_location, "code")
    };

    let code1 = run_social_flow("s1");
    let code2 = run_social_flow("s2");

    let store = Arc::clone(&h.storage.query_store);
    async move {
        let auth1 = storage::find_auth_code(store.as_ref(), &code1)
            .await
            .expect("find code1")
            .expect("code1 exists");
        let auth2 = storage::find_auth_code(store.as_ref(), &code2)
            .await
            .expect("find code2")
            .expect("code2 exists");
        assert_eq!(
            auth1.user_id, auth2.user_id,
            "second callback must reuse the linked user via user_provider_links"
        );

        // User row parses cleanly via storage::find_user_by_id (non-null password_hash='', injected clock).
        let user = storage::find_user_by_id(store.as_ref(), &auth1.user_id)
            .await
            .expect("parse_user_row succeeds")
            .expect("user exists");
        assert_eq!(user.password_hash, None);
        assert_eq!(user.created_at, 1_700_000_000_000);

        let mut links = store
            .query(
                "SELECT provider_id, upstream_subject, user_id FROM user_provider_links",
                &[],
            )
            .await
            .expect("query links");
        let mut count = 0usize;
        while let Some(row) = links.next().await {
            let row = row.expect("link row");
            assert_eq!(
                row.get_by_name::<String>("provider_id").unwrap(),
                "mock_social"
            );
            assert_eq!(
                row.get_by_name::<String>("upstream_subject").unwrap(),
                "upstream-sub-777"
            );
            assert_eq!(row.get_by_name::<String>("user_id").unwrap(), auth1.user_id);
            count += 1;
        }
        assert_eq!(count, 1, "exactly one provider link row must exist");
    }
    .block();

    let _ = upstream_handle.join();
}

// ── 7. oauth_clients.allowed_audiences Persistence Round-Trip ────────────────

#[valtron_test(threads = 2, timeout = 30000)]
async fn wave2_oauth_client_allowed_audiences_persistence_round_trip() {
    let (ctx, _) = new_sim_ctx();
    let storage = make_storage(ctx.clone());

    let (mut client_with_auds, _) = create_client_record(
        "Multi-Audience API Client",
        vec!["https://app.example/cb".into()],
        vec!["client_credentials".into()],
        vec!["api:read".into()],
        false,
        &ctx,
    )
    .expect("create client");
    client_with_auds.allowed_audiences = vec![
        "https://api.example.com".into(),
        "https://billing.example.com".into(),
    ];

    storage::store_oauth_client(storage.query_store.as_ref(), &client_with_auds)
        .await
        .expect("store client with audiences");
    let loaded = storage::find_client_by_id(storage.query_store.as_ref(), &client_with_auds.id)
        .await
        .expect("find client")
        .expect("client exists");
    assert_eq!(
        loaded.allowed_audiences,
        vec![
            "https://api.example.com".to_string(),
            "https://billing.example.com".to_string()
        ]
    );
    assert!(loaded.allows_audience("https://api.example.com"));
    assert!(loaded.allows_audience("https://billing.example.com"));
    assert!(!loaded.allows_audience("https://other.example.com"));

    // Client with default empty allowed_audiences round-trips as empty Vec.
    let (client_default, _) = create_client_record(
        "Default Audience Client",
        vec!["https://app.example/cb".into()],
        vec!["authorization_code".into()],
        vec!["openid".into()],
        true,
        &ctx,
    )
    .expect("create default client");
    storage::store_oauth_client(storage.query_store.as_ref(), &client_default)
        .await
        .expect("store default client");
    let loaded_default =
        storage::find_client_by_id(storage.query_store.as_ref(), &client_default.id)
            .await
            .expect("find default client")
            .expect("default client exists");
    assert_eq!(loaded_default.allowed_audiences, Vec::<String>::new());
    assert!(loaded_default.allows_audience(&client_default.id));
}
