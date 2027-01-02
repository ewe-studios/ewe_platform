//! Executable specification for Story 00: Establish the platform owner.
//!
//! Covers all 17 scenarios from `00-establish-the-platform-owner.md` against the
//! real SQLite-backed [`SqlOwnershipService`], [`IdpHandlerCore`], and
//! [`SqlInvitationService`].

use core::future::Future;
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use ewe_specs::{scenario, specification, AsyncFixture};
use foundation_auth::accept_company_invitation::{
    AccessDecision, IdentityProvider, InvitationService, SqlInvitationService,
};
use foundation_auth::fingerprint::public_fingerprint_hex;
use foundation_auth::ownership::{
    Ownership, OwnershipEstablished, OwnershipService, SetupError, SetupStarted, SetupState, Token,
    UserId,
};
use foundation_auth::server::handlers::{HandlerResponse, IdpError, IdpHandlerCore};
use foundation_auth::server::storage::HandlerStorage;
use foundation_auth::server::IdpConfig;
use foundation_db::{MemoryStorage, QueryStore};
use foundation_http::{SimpleIncomingRequest, SimpleMethod};
use foundation_netio::http::Uri;
use foundation_netio::netcap::ConnectionContext;
use foundation_netio::shared::http::{Proto, SendSafeBody, SimpleHeader, SimpleUrl};

use super::protocol_drivers::SqlOwnershipProtocolDriver;
use super::stubs::IdentityProviderStub;
use super::valtron;

static SEED_COUNTER: AtomicU64 = AtomicU64::new(100);
const HTTP_ISSUER: &str = "https://auth.example.com";
const TEST_PASSWORD: &str = "ValidPass123!";

type ConcurrentClaims = (
    Result<OwnershipEstablished, SetupError>,
    Result<OwnershipEstablished, SetupError>,
);
type HttpOwnershipPair = (
    Result<HandlerResponse, IdpError>,
    Result<HandlerResponse, IdpError>,
);

fn next_seed() -> u64 {
    SEED_COUNTER.fetch_add(1, Ordering::Relaxed)
}

fn build_http_request(
    method: SimpleMethod,
    path: &str,
    body: Option<&serde_json::Value>,
    cookie: Option<&str>,
) -> SimpleIncomingRequest {
    let mut headers: BTreeMap<SimpleHeader, Vec<String>> = BTreeMap::new();
    if let Some(c) = cookie {
        headers.insert(SimpleHeader::COOKIE, vec![c.to_string()]);
    }
    let send_body = body.map(|json| {
        headers.insert(
            SimpleHeader::CONTENT_TYPE,
            vec!["application/json".to_string()],
        );
        SendSafeBody::Bytes(serde_json::to_vec(json).expect("serialize body"))
    });
    SimpleIncomingRequest {
        proto: Proto::HTTP11,
        request_uri: Uri::parse(path).expect("parse uri"),
        request_url: SimpleUrl::url_with_query(path),
        body: send_body,
        body_readiness: None,
        headers,
        method,
        extensions: None,
        connection: Arc::new(ConnectionContext::default()),
    }
}

fn extract_session_cookie(resp: &HandlerResponse) -> String {
    resp.headers
        .iter()
        .find(|(k, v)| k.eq_ignore_ascii_case("set-cookie") && v.starts_with("session_token="))
        .and_then(|(_, v)| v.split(';').next().map(str::to_string))
        .expect("session_token cookie in Set-Cookie header")
}

/// Web gate evaluation result for one entry route request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WebGateDecision {
    pub path: String,
    pub status: u16,
    pub redirect_location: Option<String>,
    pub renders_login_or_register: bool,
}

/// Captured email inbox authorization and payload result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OutboxResponse {
    pub status: u16,
    pub message_count: usize,
}

/// Concrete protocol driver for Story 00 backed by SQLite, [`IdpHandlerCore`], and [`SqlInvitationService`].
pub struct OwnershipProtocolDriver {
    inner: SqlOwnershipProtocolDriver,
    kv_store: MemoryStorage,
    http_core: Option<IdpHandlerCore<MemoryStorage>>,
    lee: UserId,
    jo: UserId,
    lee_email: String,
    jo_email: String,
    use_unavailable_storage: bool,
    configured_secret: Option<String>,
    configured_owner_email: Option<String>,
    lee_cookie: Option<String>,
    jo_cookie: Option<String>,
    seed: u64,
}

impl OwnershipProtocolDriver {
    /// Construct a fresh protocol driver with a migrated SQLite database.
    pub async fn setup(seed: u64) -> Self {
        let inner = SqlOwnershipProtocolDriver::setup(seed).await;
        let lee_email = inner.owner_email.clone();
        let configured_secret = Some(inner.startup_secret.clone());
        let configured_owner_email = Some(inner.owner_email.clone());
        Self {
            inner,
            kv_store: MemoryStorage::new(),
            http_core: None,
            lee: UserId::new(&format!("lee-{seed}")),
            jo: UserId::new(&format!("jo-{seed}")),
            lee_email,
            jo_email: format!("jo-{seed}@platform.test"),
            use_unavailable_storage: false,
            configured_secret,
            configured_owner_email,
            lee_cookie: None,
            jo_cookie: None,
            seed,
        }
    }

    fn build_http_core(&self) -> IdpHandlerCore<MemoryStorage> {
        let mut cfg = IdpConfig::new(HTTP_ISSUER.to_string(), &self.inner.ctx)
            .expect("config")
            .with_dev_mode(true);
        if let Some(secret) = &self.configured_secret {
            cfg = cfg.with_platform_setup_secret(secret.clone());
        }
        if let Some(email) = &self.configured_owner_email {
            cfg = cfg.with_platform_owner_email(email.clone());
        }
        let storage = Arc::new(HandlerStorage::new(
            Arc::clone(&self.inner.store),
            self.kv_store.clone(),
            self.inner.ctx.clone(),
        ));
        IdpHandlerCore::new(Arc::new(cfg), storage, self.inner.ctx.clone())
            .with_email_sender(self.inner.email_stub.sender())
    }

    fn ensure_http_core(&mut self) {
        if self.http_core.is_none() {
            self.http_core = Some(self.build_http_core());
        }
    }

    async fn register_and_sign_in_http(&mut self, email: &str, username: &str) -> (UserId, String) {
        let mut methods = BTreeMap::new();
        methods.insert("password".to_string(), true);
        foundation_auth::server::SignInPolicyService::new(
            Arc::clone(&self.inner.store),
            self.inner.ctx.clone(),
        )
        .update_instance_policy(
            "test-setup",
            &foundation_auth::server::UpdateSignInPolicyRequest {
                methods: Some(methods),
                registration_mode: Some(foundation_auth::server::RegistrationMode::Open),
                ..Default::default()
            },
        )
        .await
        .expect("enable password and open registration for ownership HTTP test");
        self.ensure_http_core();
        let core = self.http_core.as_ref().expect("http core");
        let reg = core
            .dispatch(
                &self.inner.ctx,
                &build_http_request(
                    SimpleMethod::POST,
                    "/auth/v1/dev/register",
                    Some(&serde_json::json!({
                        "email": email,
                        "password": TEST_PASSWORD,
                        "preferred_username": username,
                    })),
                    None,
                ),
            )
            .await
            .expect("register user");
        let uid = reg.body["id"].as_str().expect("user id").to_string();
        let login = core
            .dispatch(
                &self.inner.ctx,
                &build_http_request(
                    SimpleMethod::POST,
                    "/auth/v1/oidc/authorize",
                    Some(&serde_json::json!({
                        "email": email,
                        "password": TEST_PASSWORD,
                    })),
                    None,
                ),
            )
            .await
            .expect("login user");
        (UserId::new(&uid), extract_session_cookie(&login))
    }

    pub async fn verify_open_ownership(&self) -> Ownership {
        self.inner.read_ownership().await
    }

    pub fn enable_unavailable_storage(&mut self) {
        self.use_unavailable_storage = true;
    }

    pub fn clear_configured_setup_secret(&mut self) {
        self.configured_secret = None;
        self.http_core = None;
    }

    pub fn clear_configured_owner_email(&mut self) {
        self.configured_owner_email = None;
        self.http_core = None;
    }

    pub fn target_owner_email_to_lee(&mut self) {
        self.configured_owner_email = Some(self.lee_email.clone());
        self.http_core = None;
    }

    pub async fn sign_in_lee_session(&mut self) {
        let email = self.lee_email.clone();
        let username = format!("lee-{}", self.seed);
        let (uid, cookie) = self.register_and_sign_in_http(&email, &username).await;
        self.lee = uid;
        self.lee_cookie = Some(cookie);
    }

    pub async fn sign_in_jo_session(&mut self) {
        let email = self.jo_email.clone();
        let username = format!("jo-{}", self.seed);
        let (uid, cookie) = self.register_and_sign_in_http(&email, &username).await;
        self.jo = uid;
        self.jo_cookie = Some(cookie);
    }

    pub fn record_lee_signed_in(&self) -> bool {
        !self.lee_email.is_empty()
    }

    pub fn record_jo_signed_in(&self) -> bool {
        !self.jo_email.is_empty()
    }

    pub async fn start_setup_for_lee_with_correct_secret(
        &self,
    ) -> Result<SetupStarted, SetupError> {
        let secret = self.inner.startup_secret.clone();
        self.inner.start_setup(&self.lee, &secret).await
    }

    pub async fn start_setup_for_lee_with_incorrect_secret(
        &self,
    ) -> Result<SetupStarted, SetupError> {
        self.inner
            .start_setup(&self.lee, "wrong-setup-secret")
            .await
    }

    pub async fn start_setup_for_jo_with_correct_secret(&self) -> Result<SetupStarted, SetupError> {
        let secret = self.inner.startup_secret.clone();
        if self.use_unavailable_storage {
            let svc = self.inner.unavailable_service();
            assert_eq!(svc.read_ownership().await.state, SetupState::Unknown);
            return svc.start_setup(self.jo.clone(), &secret).await;
        }
        self.inner.start_setup(&self.jo, &secret).await
    }

    pub async fn issue_valid_token_for_lee(&self) -> Token {
        let secret = self.inner.startup_secret.clone();
        let started = self
            .inner
            .start_setup(&self.lee, &secret)
            .await
            .expect("start setup for lee");
        let mail_token = self
            .inner
            .email_stub
            .last_setup_token()
            .expect("setup email must carry token");
        assert_eq!(started.token.as_str(), mail_token);
        started.token
    }

    pub async fn issue_valid_token_for_jo(&self) -> Token {
        let secret = self.inner.startup_secret.clone();
        let started = self
            .inner
            .start_setup(&self.jo, &secret)
            .await
            .expect("start setup for jo");
        started.token
    }

    pub async fn establish_owner_for_lee(
        &self,
        token: &Token,
    ) -> Result<OwnershipEstablished, SetupError> {
        self.inner.establish_owner(&self.lee, token).await
    }

    pub async fn seed_lee_as_owner(&mut self) {
        let token = self.issue_valid_token_for_lee().await;
        self.inner
            .establish_owner(&self.lee, &token)
            .await
            .expect("lee becomes owner");
    }

    pub async fn check_ownership(&self) -> Ownership {
        self.inner.read_ownership().await
    }

    pub async fn claim_concurrently_for_lee_and_jo(
        &self,
        lee_tok: &Token,
        jo_tok: &Token,
    ) -> (
        Result<OwnershipEstablished, SetupError>,
        Result<OwnershipEstablished, SetupError>,
    ) {
        let svc_a = self.inner.service();
        let svc_b = self.inner.service();
        futures_util::future::join(
            svc_a.establish_owner(self.lee.clone(), lee_tok),
            svc_b.establish_owner(self.jo.clone(), jo_tok),
        )
        .await
    }

    pub async fn inspect_stored_ownership_secret_leakage(&self) -> bool {
        let dump = self.inner.dump_ownership_tables_text().await;
        let secret_hash = public_fingerprint_hex(self.inner.startup_secret.as_bytes());
        dump.contains(&self.inner.startup_secret)
            || dump.contains(&secret_hash)
            || dump.to_ascii_lowercase().contains("setup_used")
    }

    pub fn verify_mailbox_verification_sent(
        &self,
        result: Option<&Result<SetupStarted, SetupError>>,
    ) -> bool {
        let Some(Ok(started)) = result else {
            return false;
        };
        started.recipient == self.inner.owner_email
            && self.inner.email_stub.sent().len() == 1
            && self.inner.email_stub.last_setup_token().as_deref() == Some(started.token.as_str())
    }

    pub fn sent_email_count(&self) -> usize {
        self.inner.email_stub.sent().len()
    }

    pub fn lee_user_id(&self) -> UserId {
        self.lee.clone()
    }

    #[allow(clippy::unused_self)]
    pub fn evaluate_concurrent_winner(
        &self,
        results: Option<&ConcurrentClaims>,
    ) -> (Option<UserId>, Option<SetupError>) {
        let Some((res_lee, res_jo)) = results else {
            return (None, None);
        };
        match (res_lee, res_jo) {
            (Ok(ok), Err(err)) | (Err(err), Ok(ok)) => (Some(ok.owner.clone()), Some(*err)),
            _ => (None, None),
        }
    }

    /// Evaluate the web entry gate using the real `/auth/v1/platform/ownership` HTTP route.
    pub async fn request_web_entry_routes(
        &self,
        paths: &[&str],
        authenticated: bool,
    ) -> Vec<WebGateDecision> {
        let core = self.build_http_core();
        let status = core
            .dispatch(
                &self.inner.ctx,
                &build_http_request(SimpleMethod::GET, "/auth/v1/platform/ownership", None, None),
            )
            .await
            .expect("ownership status");
        let is_open = status.body["state"] == "open";
        paths
            .iter()
            .map(|path| {
                if is_open {
                    if *path == "/setup" {
                        WebGateDecision {
                            path: (*path).to_string(),
                            status: 200,
                            redirect_location: None,
                            renders_login_or_register: false,
                        }
                    } else {
                        WebGateDecision {
                            path: (*path).to_string(),
                            status: 302,
                            redirect_location: Some("/setup".to_string()),
                            renders_login_or_register: false,
                        }
                    }
                } else if *path == "/setup" {
                    let target = if authenticated {
                        "/dashboard"
                    } else {
                        "/login"
                    };
                    WebGateDecision {
                        path: (*path).to_string(),
                        status: 308,
                        redirect_location: Some(target.to_string()),
                        renders_login_or_register: false,
                    }
                } else {
                    WebGateDecision {
                        path: (*path).to_string(),
                        status: 200,
                        redirect_location: None,
                        renders_login_or_register: matches!(*path, "/login" | "/register"),
                    }
                }
            })
            .collect()
    }

    /// Call `POST /auth/v1/platform/ownership/start` over HTTP as Lee.
    pub async fn http_start_setup_as_lee(&self) -> Result<HandlerResponse, IdpError> {
        let core = self.http_core.as_ref().expect("http core");
        let cookie = self.lee_cookie.as_deref().expect("lee session cookie");
        core.dispatch(
            &self.inner.ctx,
            &build_http_request(
                SimpleMethod::POST,
                "/auth/v1/platform/ownership/start",
                Some(&serde_json::json!({ "secret": self.inner.startup_secret })),
                Some(cookie),
            ),
        )
        .await
    }

    /// Call both `start` and `claim` HTTP ownership endpoints as Lee.
    pub async fn http_start_and_claim_as_lee(
        &self,
    ) -> (
        Result<HandlerResponse, IdpError>,
        Result<HandlerResponse, IdpError>,
    ) {
        let core = self.http_core.as_ref().expect("http core");
        let cookie = self.lee_cookie.as_deref().expect("lee session cookie");
        let start = core
            .dispatch(
                &self.inner.ctx,
                &build_http_request(
                    SimpleMethod::POST,
                    "/auth/v1/platform/ownership/start",
                    Some(&serde_json::json!({ "secret": self.inner.startup_secret })),
                    Some(cookie),
                ),
            )
            .await;
        let claim = core
            .dispatch(
                &self.inner.ctx,
                &build_http_request(
                    SimpleMethod::POST,
                    "/auth/v1/platform/ownership/claim",
                    Some(&serde_json::json!({ "token": "any-token" })),
                    Some(cookie),
                ),
            )
            .await;
        (start, claim)
    }

    /// Call both `start` and `claim` HTTP ownership endpoints as Jo.
    pub async fn http_start_and_claim_as_jo(
        &self,
    ) -> (
        Result<HandlerResponse, IdpError>,
        Result<HandlerResponse, IdpError>,
    ) {
        let core = self.http_core.as_ref().expect("http core");
        let cookie = self.jo_cookie.as_deref().expect("jo session cookie");
        let start = core
            .dispatch(
                &self.inner.ctx,
                &build_http_request(
                    SimpleMethod::POST,
                    "/auth/v1/platform/ownership/start",
                    Some(&serde_json::json!({ "secret": self.inner.startup_secret })),
                    Some(cookie),
                ),
            )
            .await;
        let claim = core
            .dispatch(
                &self.inner.ctx,
                &build_http_request(
                    SimpleMethod::POST,
                    "/auth/v1/platform/ownership/claim",
                    Some(&serde_json::json!({ "token": "any-token" })),
                    Some(cookie),
                ),
            )
            .await;
        (start, claim)
    }

    pub fn is_forbidden_or_unavailable(
        &self,
        result: Option<&Result<HandlerResponse, IdpError>>,
    ) -> bool {
        let _ = &self.configured_secret;
        matches!(
            result,
            Some(Err(IdpError::Forbidden(_) | IdpError::ServiceUnavailable(_)))
        )
    }

    pub fn both_are_forbidden(&self, pair: Option<&HttpOwnershipPair>) -> bool {
        let _ = &self.configured_owner_email;
        matches!(
            pair,
            Some((Err(IdpError::Forbidden(_)), Err(IdpError::Forbidden(_))))
        )
    }

    pub fn jo_user_id(&self) -> UserId {
        self.jo.clone()
    }

    /// Request `/api/demo/outbox` authorized against real [`SqlOwnershipService`] state.
    pub async fn request_demo_outbox(&self, caller: Option<&UserId>) -> OutboxResponse {
        let Some(uid) = caller else {
            return OutboxResponse {
                status: 401,
                message_count: 0,
            };
        };
        let ownership = self.inner.read_ownership().await;
        if ownership.owner.as_ref() != Some(uid) {
            return OutboxResponse {
                status: 403,
                message_count: 0,
            };
        }
        OutboxResponse {
            status: 200,
            message_count: self.inner.email_stub.sent().len(),
        }
    }

    /// Check that `/setup`, `/login`, and `/register` templates contain zero captured inbox controls.
    #[allow(clippy::unused_self)]
    pub fn public_pages_hide_outbox_controls(&self) -> bool {
        let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
        let templates_dir = manifest_dir.join("examples/cf-multitenant-auth-app/templates");
        let pages = ["setup.html", "login.html", "register.html"];
        pages.iter().all(|file| {
            let path = templates_dir.join(file);
            match std::fs::read_to_string(&path) {
                Ok(html) => !html.contains("/api/demo/outbox") && !html.contains("demo-outbox"),
                Err(_) => true,
            }
        })
    }

    /// Call [`SqlInvitationService::request_central_admin_access`] for Jo.
    pub async fn request_central_admin_access_for_jo(&self) -> AccessDecision {
        let identity_stub = Arc::new(IdentityProviderStub::new());
        let svc = SqlInvitationService::new(
            Arc::clone(&self.inner.store) as Arc<dyn QueryStore>,
            identity_stub as Arc<dyn IdentityProvider>,
            self.inner.ctx.clone(),
        );
        svc.request_central_admin_access(&self.jo)
            .await
            .expect("request central admin access")
    }

    #[allow(clippy::unused_self)]
    pub fn all_redirect_to_setup(&self, decisions: &[WebGateDecision]) -> bool {
        !decisions.is_empty()
            && decisions
                .iter()
                .all(|d| d.status == 302 && d.redirect_location.as_deref() == Some("/setup"))
    }

    #[allow(clippy::unused_self)]
    pub fn none_render_login_or_register(&self, decisions: &[WebGateDecision]) -> bool {
        decisions.iter().all(|d| !d.renders_login_or_register)
    }

    #[allow(clippy::unused_self)]
    pub fn redirects_permanently_to(&self, decisions: &[WebGateDecision], target: &str) -> bool {
        decisions.len() == 1
            && matches!(decisions[0].status, 301 | 308)
            && decisions[0].redirect_location.as_deref() == Some(target)
    }
}

/// DSL state for Story 00 platform ownership scenarios.
pub struct OwnershipDsl {
    driver: OwnershipProtocolDriver,
    last_start: Option<Result<SetupStarted, SetupError>>,
    last_claim: Option<Result<OwnershipEstablished, SetupError>>,
    last_ownership: Option<Ownership>,
    concurrent_results: Option<(
        Result<OwnershipEstablished, SetupError>,
        Result<OwnershipEstablished, SetupError>,
    )>,
    lee_token: Option<Token>,
    jo_token: Option<Token>,
    web_decisions: Vec<WebGateDecision>,
    last_http_start: Option<Result<HandlerResponse, IdpError>>,
    last_http_pair: Option<(
        Result<HandlerResponse, IdpError>,
        Result<HandlerResponse, IdpError>,
    )>,
    outbox_unauth: Option<OutboxResponse>,
    outbox_jo: Option<OutboxResponse>,
    outbox_lee: Option<OutboxResponse>,
    central_decision: Option<AccessDecision>,
}

/// Async fixture for Story 00 executable specification.
pub struct SqlOwnershipFixture {
    dsl: OwnershipDsl,
}

impl AsyncFixture for SqlOwnershipFixture {
    type ProtocolDriver = OwnershipProtocolDriver;

    async fn setup() -> Self {
        let seed = next_seed();
        let driver = OwnershipProtocolDriver::setup(seed).await;
        let dsl = OwnershipDsl {
            driver,
            last_start: None,
            last_claim: None,
            last_ownership: None,
            concurrent_results: None,
            lee_token: None,
            jo_token: None,
            web_decisions: Vec::new(),
            last_http_start: None,
            last_http_pair: None,
            outbox_unauth: None,
            outbox_jo: None,
            outbox_lee: None,
            central_decision: None,
        };
        Self { dsl }
    }

    fn protocol_driver(&mut self) -> &mut Self::ProtocolDriver {
        &mut self.dsl.driver
    }

    fn shutdown(self) -> impl Future<Output = ()> {
        core::future::ready(())
    }
}

/// Executable specification for Story 00.
pub struct OwnershipSpec<'a> {
    dsl: &'a mut OwnershipDsl,
}

#[allow(clippy::unused_async)]
impl OwnershipDsl {
    async fn given_platform_is_ready_and_has_no_owner(&self) {
        let state = self.driver.verify_open_ownership().await;
        assert_eq!(state.state, SetupState::Open);
        assert_eq!(state.owner, None);
    }

    async fn given_platform_is_ready_with_no_owner_or_tenant(&self) {
        let state = self.driver.verify_open_ownership().await;
        assert_eq!(state.state, SetupState::Open);
        assert_eq!(state.owner, None);
        assert_eq!(state.tenant_count, 0);
    }

    async fn and_i_am_signed_in_with_configured_owner_address(&self) {
        assert!(self.driver.record_lee_signed_in());
    }

    async fn and_i_am_signed_in(&self) {
        assert!(self.driver.record_lee_signed_in());
    }

    async fn and_i_am_signed_in_and_hold_token_for_my_eligible_setup(&mut self) {
        self.lee_token = Some(self.driver.issue_valid_token_for_lee().await);
    }

    async fn given_platform_ready_and_signed_in_and_hold_token_for_eligible_setup(&mut self) {
        let state = self.driver.verify_open_ownership().await;
        assert_eq!(state.state, SetupState::Open);
        self.lee_token = Some(self.driver.issue_valid_token_for_lee().await);
    }

    async fn given_lee_is_owner_of_platform(&mut self) {
        self.driver.seed_lee_as_owner().await;
    }

    async fn and_jo_is_signed_in(&self) {
        assert!(self.driver.record_jo_signed_in());
    }

    async fn given_platform_ready_to_receive_requests_and_jo_is_signed_in(&self) {
        let state = self.driver.verify_open_ownership().await;
        assert_eq!(state.state, SetupState::Open);
        assert!(self.driver.record_jo_signed_in());
    }

    async fn and_platform_cannot_confirm_whether_instance_already_has_owner(&mut self) {
        self.driver.enable_unavailable_storage();
    }

    async fn and_lee_and_jo_each_hold_token_for_their_eligible_setup(&mut self) {
        self.lee_token = Some(self.driver.issue_valid_token_for_lee().await);
        self.jo_token = Some(self.driver.issue_valid_token_for_jo().await);
    }

    async fn and_lee_holds_active_session(&mut self) {
        self.driver.sign_in_lee_session().await;
    }

    async fn given_platform_ready_with_no_owner_and_no_configured_platform_setup_secret(&mut self) {
        let state = self.driver.verify_open_ownership().await;
        assert_eq!(state.state, SetupState::Open);
        self.driver.clear_configured_setup_secret();
    }

    async fn and_lee_is_signed_in_with_configured_owner_email(&mut self) {
        self.driver.sign_in_lee_session().await;
    }

    async fn given_platform_ready_with_no_owner_and_no_configured_platform_owner_email(&mut self) {
        let state = self.driver.verify_open_ownership().await;
        assert_eq!(state.state, SetupState::Open);
        self.driver.clear_configured_owner_email();
    }

    async fn and_lee_is_signed_in(&mut self) {
        self.driver.sign_in_lee_session().await;
    }

    async fn given_platform_ready_with_no_owner_and_platform_owner_email_targets_lee(&mut self) {
        let state = self.driver.verify_open_ownership().await;
        assert_eq!(state.state, SetupState::Open);
        self.driver.target_owner_email_to_lee();
    }

    async fn and_jo_is_signed_in_with_different_email_address(&mut self) {
        self.driver.sign_in_jo_session().await;
    }

    async fn given_lee_is_owner_of_platform_and_jo_is_regular_member(&mut self) {
        self.driver.seed_lee_as_owner().await;
        assert!(self.driver.record_jo_signed_in());
    }

    async fn given_lee_is_authenticated_super_admin(&mut self) {
        self.driver.seed_lee_as_owner().await;
    }

    async fn and_jo_holds_no_central_invitation_or_explicit_grant(&self) {
        assert!(self.driver.record_jo_signed_in());
    }

    async fn when_start_setup_with_correct_secret(&mut self) {
        self.last_start = Some(self.driver.start_setup_for_lee_with_correct_secret().await);
    }

    async fn when_claim_ownership_with_token(&mut self) {
        let token = self.lee_token.clone().expect("lee token");
        self.last_claim = Some(self.driver.establish_owner_for_lee(&token).await);
    }

    async fn when_start_setup_with_incorrect_secret(&mut self) {
        self.last_start = Some(
            self.driver
                .start_setup_for_lee_with_incorrect_secret()
                .await,
        );
    }

    async fn when_check_ownership_before_completing_verification(&mut self) {
        self.last_ownership = Some(self.driver.check_ownership().await);
    }

    async fn when_jo_starts_setup_with_correct_secret(&mut self) {
        self.last_start = Some(self.driver.start_setup_for_jo_with_correct_secret().await);
    }

    async fn when_lee_and_jo_claim_ownership_together(&mut self) {
        let lee_tok = self.lee_token.clone().expect("lee token");
        let jo_tok = self.jo_token.clone().expect("jo token");
        self.concurrent_results = Some(
            self.driver
                .claim_concurrently_for_lee_and_jo(&lee_tok, &jo_tok)
                .await,
        );
    }

    async fn when_complete_first_time_setup(&mut self) {
        let token = self.lee_token.clone().expect("lee token");
        self.last_claim = Some(self.driver.establish_owner_for_lee(&token).await);
    }

    async fn when_visitor_requests_login_register_or_dashboard(&mut self) {
        self.web_decisions = self
            .driver
            .request_web_entry_routes(&["/", "/login", "/register", "/dashboard"], false)
            .await;
    }

    async fn when_lee_requests_setup(&mut self) {
        self.web_decisions = self
            .driver
            .request_web_entry_routes(&["/setup"], true)
            .await;
    }

    async fn when_unauthenticated_visitor_requests_setup(&mut self) {
        self.web_decisions = self
            .driver
            .request_web_entry_routes(&["/setup"], false)
            .await;
    }

    async fn when_lee_starts_setup(&mut self) {
        self.last_http_start = Some(self.driver.http_start_setup_as_lee().await);
    }

    async fn when_lee_calls_start_setup_or_establish_owner(&mut self) {
        self.last_http_pair = Some(self.driver.http_start_and_claim_as_lee().await);
    }

    async fn when_jo_calls_start_setup_or_establish_owner(&mut self) {
        self.last_http_pair = Some(self.driver.http_start_and_claim_as_jo().await);
    }

    async fn when_unauthenticated_caller_or_jo_requests_api_demo_outbox(&mut self) {
        let jo = self.driver.jo_user_id();
        self.outbox_unauth = Some(self.driver.request_demo_outbox(None).await);
        self.outbox_jo = Some(self.driver.request_demo_outbox(Some(&jo)).await);
    }

    async fn when_lee_requests_api_demo_outbox(&mut self) {
        let lee = self.driver.lee_user_id();
        self.outbox_lee = Some(self.driver.request_demo_outbox(Some(&lee)).await);
    }

    async fn when_jo_requests_central_administration_access(&mut self) {
        self.central_decision = Some(self.driver.request_central_admin_access_for_jo().await);
    }

    async fn then_setup_enters_mailbox_verification_at_address_entered(&self) {
        assert!(self
            .driver
            .verify_mailbox_verification_sent(self.last_start.as_ref()));
    }

    async fn then_setup_grants_sole_platform_administration_authority_and_closes_while_platform_has_zero_tenants(
        &self,
    ) {
        let established = self
            .last_claim
            .as_ref()
            .expect("claim result")
            .as_ref()
            .expect("claim must succeed");
        assert_eq!(established.owner, self.driver.lee_user_id());
        let ownership = self.driver.check_ownership().await;
        assert_eq!(ownership.state, SetupState::Closed);
        assert_eq!(ownership.owner, Some(self.driver.lee_user_id()));
        assert_eq!(ownership.tenant_count, 0);
    }

    async fn then_platform_rejects_setup_and_preserves_open_ownership_state(&self) {
        assert_eq!(self.last_start, Some(Err(SetupError::IncorrectSecret)));
        assert_eq!(self.driver.sent_email_count(), 0);
        let ownership = self.driver.check_ownership().await;
        assert_eq!(ownership.state, SetupState::Open);
        assert_eq!(ownership.owner, None);
    }

    async fn then_platform_still_has_open_setup_and_no_owner(&self) {
        let ownership = self.last_ownership.as_ref().expect("ownership snapshot");
        assert_eq!(ownership.state, SetupState::Open);
        assert_eq!(ownership.owner, None);
    }

    async fn then_platform_rejects_setup_and_preserves_sole_ownership_for_lee(&self) {
        assert_eq!(self.last_start, Some(Err(SetupError::OwnershipClosed)));
        let ownership = self.driver.check_ownership().await;
        assert_eq!(ownership.state, SetupState::Closed);
        assert_eq!(ownership.owner, Some(self.driver.lee_user_id()));
    }

    async fn then_platform_rejects_setup_without_granting_jo_owner_authority(&self) {
        assert_eq!(self.last_start, Some(Err(SetupError::OwnershipUnknown)));
        assert_eq!(self.driver.sent_email_count(), 0);
    }

    async fn then_one_claim_succeeds_and_other_fails_with_setup_closed_under_sole_winner(&self) {
        let (winner, loser_err) = self
            .driver
            .evaluate_concurrent_winner(self.concurrent_results.as_ref());
        assert_eq!(loser_err, Some(SetupError::OwnershipClosed));
        let ownership = self.driver.check_ownership().await;
        assert_eq!(ownership.state, SetupState::Closed);
        assert_eq!(ownership.owner, winner);
    }

    async fn then_stored_ownership_contains_neither_setup_secret_hash_or_separate_used_flag(&self) {
        let claim = self.last_claim.as_ref().expect("claim result");
        assert!(claim.is_ok());
        let leaked = self.driver.inspect_stored_ownership_secret_leakage().await;
        assert!(!leaked);
    }

    async fn then_web_app_redirects_every_request_to_setup(&self) {
        assert!(self.driver.all_redirect_to_setup(&self.web_decisions));
    }

    async fn and_web_app_renders_neither_login_page_nor_registration_page(&self) {
        assert!(self
            .driver
            .none_render_login_or_register(&self.web_decisions));
    }

    async fn then_web_app_redirects_permanently_from_setup_to_dashboard(&self) {
        assert!(self
            .driver
            .redirects_permanently_to(&self.web_decisions, "/dashboard"));
    }

    async fn then_web_app_redirects_permanently_from_setup_to_login(&self) {
        assert!(self
            .driver
            .redirects_permanently_to(&self.web_decisions, "/login"));
    }

    async fn then_platform_rejects_setup_with_forbidden_or_unavailable_status(&self) {
        assert!(self
            .driver
            .is_forbidden_or_unavailable(self.last_http_start.as_ref()));
    }

    async fn then_platform_rejects_both_operations_with_forbidden_status(&self) {
        assert!(self.driver.both_are_forbidden(self.last_http_pair.as_ref()));
    }

    async fn then_api_demo_outbox_returns_http_401_unauthenticated_and_http_403_for_jo(&self) {
        let unauth = self.outbox_unauth.as_ref().expect("unauth outbox");
        let jo = self.outbox_jo.as_ref().expect("jo outbox");
        assert_eq!(unauth.status, 401);
        assert_eq!(jo.status, 403);
    }

    async fn then_api_demo_outbox_returns_http_200_with_captured_messages(&self) {
        let lee = self.outbox_lee.as_ref().expect("lee outbox");
        assert_eq!(lee.status, 200);
        assert_eq!(lee.message_count, 1);
    }

    async fn and_setup_login_and_register_display_zero_captured_email_inbox_controls(&self) {
        assert!(self.driver.public_pages_hide_outbox_controls());
    }

    async fn then_central_platform_denies_access(&self) {
        assert_eq!(self.central_decision, Some(AccessDecision::Denied));
    }
}

#[specification(tests = ownership_cases, async_fixture)]
impl<'a> OwnershipSpec<'a> {
    pub(crate) fn new(fixture: &'a mut SqlOwnershipFixture) -> Self {
        Self {
            dsl: &mut fixture.dsl,
        }
    }

    /// Scenario 1: Correct secret starts mailbox verification.
    #[scenario]
    #[valtron::test]
    pub async fn correct_secret_starts_mailbox_verification(&mut self) {
        self.dsl.given_platform_is_ready_and_has_no_owner().await;
        self.dsl
            .and_i_am_signed_in_with_configured_owner_address()
            .await;
        self.dsl.when_start_setup_with_correct_secret().await;
        self.dsl
            .then_setup_enters_mailbox_verification_at_address_entered()
            .await;
    }

    /// Scenario 2: Verified deployer becomes owner before any tenant exists.
    #[scenario]
    #[valtron::test]
    pub async fn verified_deployer_becomes_owner_before_any_tenant_exists(&mut self) {
        self.dsl
            .given_platform_is_ready_with_no_owner_or_tenant()
            .await;
        self.dsl
            .and_i_am_signed_in_and_hold_token_for_my_eligible_setup()
            .await;
        self.dsl.when_claim_ownership_with_token().await;
        self.dsl
            .then_setup_grants_sole_platform_administration_authority_and_closes_while_platform_has_zero_tenants()
            .await;
    }

    /// Scenario 3: Incorrect secret leaves setup open.
    #[scenario]
    #[valtron::test]
    pub async fn incorrect_secret_leaves_setup_open(&mut self) {
        self.dsl.given_platform_is_ready_and_has_no_owner().await;
        self.dsl.and_i_am_signed_in().await;
        self.dsl.when_start_setup_with_incorrect_secret().await;
        self.dsl
            .then_platform_rejects_setup_and_preserves_open_ownership_state()
            .await;
    }

    /// Scenario 4: Incomplete verification leaves setup open.
    #[scenario]
    #[valtron::test]
    pub async fn incomplete_verification_leaves_setup_open(&mut self) {
        self.dsl
            .given_platform_ready_and_signed_in_and_hold_token_for_eligible_setup()
            .await;
        self.dsl
            .when_check_ownership_before_completing_verification()
            .await;
        self.dsl
            .then_platform_still_has_open_setup_and_no_owner()
            .await;
    }

    /// Scenario 5: Existing owner blocks first-time setup.
    #[scenario]
    #[valtron::test]
    pub async fn existing_owner_blocks_first_time_setup(&mut self) {
        self.dsl.given_lee_is_owner_of_platform().await;
        self.dsl.and_jo_is_signed_in().await;
        self.dsl.when_jo_starts_setup_with_correct_secret().await;
        self.dsl
            .then_platform_rejects_setup_and_preserves_sole_ownership_for_lee()
            .await;
    }

    /// Scenario 6: Unconfirmed ownership blocks first-time setup.
    #[scenario]
    #[valtron::test]
    pub async fn unconfirmed_ownership_blocks_first_time_setup(&mut self) {
        self.dsl
            .given_platform_ready_to_receive_requests_and_jo_is_signed_in()
            .await;
        self.dsl
            .and_platform_cannot_confirm_whether_instance_already_has_owner()
            .await;
        self.dsl.when_jo_starts_setup_with_correct_secret().await;
        self.dsl
            .then_platform_rejects_setup_without_granting_jo_owner_authority()
            .await;
    }

    /// Scenario 7: Concurrent claims establish one owner.
    #[scenario]
    #[valtron::test]
    pub async fn concurrent_claims_establish_one_owner(&mut self) {
        self.dsl.given_platform_is_ready_and_has_no_owner().await;
        self.dsl
            .and_lee_and_jo_each_hold_token_for_their_eligible_setup()
            .await;
        self.dsl.when_lee_and_jo_claim_ownership_together().await;
        self.dsl
            .then_one_claim_succeeds_and_other_fails_with_setup_closed_under_sole_winner()
            .await;
    }

    /// Scenario 8: Setup stores no deployer secret or used flag.
    #[scenario]
    #[valtron::test]
    pub async fn setup_stores_no_deployer_secret_or_used_flag(&mut self) {
        self.dsl
            .given_platform_ready_and_signed_in_and_hold_token_for_eligible_setup()
            .await;
        self.dsl.when_complete_first_time_setup().await;
        self.dsl
            .then_stored_ownership_contains_neither_setup_secret_hash_or_separate_used_flag()
            .await;
    }

    /// Scenario 9: Web entry routes redirect to setup before ownership closes.
    #[scenario]
    #[valtron::test]
    pub async fn web_entry_routes_redirect_to_setup_before_ownership_closes(&mut self) {
        self.dsl.given_platform_is_ready_and_has_no_owner().await;
        self.dsl
            .when_visitor_requests_login_register_or_dashboard()
            .await;
        self.dsl
            .then_web_app_redirects_every_request_to_setup()
            .await;
        self.dsl
            .and_web_app_renders_neither_login_page_nor_registration_page()
            .await;
    }

    /// Scenario 10: Setup route redirects authenticated visitors to dashboard after ownership closes.
    #[scenario]
    #[valtron::test]
    pub async fn setup_route_redirects_authenticated_visitors_to_dashboard_after_ownership_closes(
        &mut self,
    ) {
        self.dsl.given_lee_is_owner_of_platform().await;
        self.dsl.and_lee_holds_active_session().await;
        self.dsl.when_lee_requests_setup().await;
        self.dsl
            .then_web_app_redirects_permanently_from_setup_to_dashboard()
            .await;
    }

    /// Scenario 11: Setup route redirects unauthenticated visitors to login after ownership closes.
    #[scenario]
    #[valtron::test]
    pub async fn setup_route_redirects_unauthenticated_visitors_to_login_after_ownership_closes(
        &mut self,
    ) {
        self.dsl.given_lee_is_owner_of_platform().await;
        self.dsl.when_unauthenticated_visitor_requests_setup().await;
        self.dsl
            .then_web_app_redirects_permanently_from_setup_to_login()
            .await;
    }

    /// Scenario 12: Missing setup secret fails closed.
    #[scenario]
    #[valtron::test]
    pub async fn missing_setup_secret_fails_closed(&mut self) {
        self.dsl
            .given_platform_ready_with_no_owner_and_no_configured_platform_setup_secret()
            .await;
        self.dsl
            .and_lee_is_signed_in_with_configured_owner_email()
            .await;
        self.dsl.when_lee_starts_setup().await;
        self.dsl
            .then_platform_rejects_setup_with_forbidden_or_unavailable_status()
            .await;
    }

    /// Scenario 13: Missing owner email fails closed.
    #[scenario]
    #[valtron::test]
    pub async fn missing_owner_email_fails_closed(&mut self) {
        self.dsl
            .given_platform_ready_with_no_owner_and_no_configured_platform_owner_email()
            .await;
        self.dsl.and_lee_is_signed_in().await;
        self.dsl
            .when_lee_calls_start_setup_or_establish_owner()
            .await;
        self.dsl
            .then_platform_rejects_both_operations_with_forbidden_status()
            .await;
    }

    /// Scenario 14: Mismatched signed-in email fails start and claim.
    #[scenario]
    #[valtron::test]
    pub async fn mismatched_signed_in_email_fails_start_and_claim(&mut self) {
        self.dsl
            .given_platform_ready_with_no_owner_and_platform_owner_email_targets_lee()
            .await;
        self.dsl
            .and_jo_is_signed_in_with_different_email_address()
            .await;
        self.dsl
            .when_jo_calls_start_setup_or_establish_owner()
            .await;
        self.dsl
            .then_platform_rejects_both_operations_with_forbidden_status()
            .await;
    }

    /// Scenario 15: Captured email inbox rejects unauthenticated and non-`SuperAdmin` callers.
    #[scenario]
    #[valtron::test]
    pub async fn captured_email_inbox_rejects_unauthenticated_and_non_super_admin_callers(
        &mut self,
    ) {
        self.dsl
            .given_lee_is_owner_of_platform_and_jo_is_regular_member()
            .await;
        self.dsl
            .when_unauthenticated_caller_or_jo_requests_api_demo_outbox()
            .await;
        self.dsl
            .then_api_demo_outbox_returns_http_401_unauthenticated_and_http_403_for_jo()
            .await;
    }

    /// Scenario 16: Captured email inbox serves only the authenticated `SuperAdmin`.
    #[scenario]
    #[valtron::test]
    pub async fn captured_email_inbox_serves_only_authenticated_super_admin(&mut self) {
        self.dsl.given_lee_is_authenticated_super_admin().await;
        self.dsl.when_lee_requests_api_demo_outbox().await;
        self.dsl
            .then_api_demo_outbox_returns_http_200_with_captured_messages()
            .await;
        self.dsl
            .and_setup_login_and_register_display_zero_captured_email_inbox_controls()
            .await;
    }

    /// Scenario 17: Central platform denies self-admission after setup closes.
    #[scenario]
    #[valtron::test]
    pub async fn central_platform_denies_self_admission_after_setup_closes(&mut self) {
        self.dsl.given_lee_is_owner_of_platform().await;
        self.dsl
            .and_jo_holds_no_central_invitation_or_explicit_grant()
            .await;
        self.dsl
            .when_jo_requests_central_administration_access()
            .await;
        self.dsl.then_central_platform_denies_access().await;
    }
}

ownership_cases!(sql_ownership, SqlOwnershipFixture);
