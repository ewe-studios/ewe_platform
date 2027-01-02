//! Integration tests for instance and per-tenant sign-in methods and registration policy.

use std::collections::BTreeMap;
use std::sync::Arc;

use foundation_auth::company_access::{AccountId, Role, SqlTenantRoleService, TenantId, TenantRoleService};
use foundation_auth::delegated_admin::{DelegatedAdminService, DelegatedScope, SqlDelegatedAdminService, TenantAppId};
use foundation_auth::manage_company_members::{
    EmailAddress, InvitationConfig, MemberManagementService, SqlMemberManagementService,
};
use foundation_auth::ownership::{OwnershipConfig, OwnershipService, SqlOwnershipService, Token, UserId};
use foundation_auth::server::handlers::{HandlerResponse, IdpError, IdpHandlerCore};
use foundation_auth::server::models::{OAuthClient, User};
use foundation_auth::server::services::{
    hash_password, AuditOutcome, MemoryAuditSink, PendingSignInStore, ProviderCrypto,
    ProviderService,
};
use foundation_auth::server::storage::{self, HandlerStorage};
use foundation_auth::server::IdpConfig;
use foundation_auth::shared::auth_session::UpstreamAuthSession;
use foundation_auth::UpstreamProvider;
use foundation_context::{Clock, Ctx};
use foundation_core::valtron::{valtron_test, SimulatedClock};
use foundation_db::{MemoryStorage, QueryStore};
use foundation_email::{EmailSender, MemoryEmailSender};
use foundation_http::{SimpleIncomingRequest, SimpleMethod};
use foundation_netio::http::Uri;
use foundation_netio::netcap::ConnectionContext;
use foundation_netio::shared::http::{Proto, SendSafeBody, SimpleHeader, SimpleUrl};
use serde_json::{json, Value};
use std::time::Duration;
use tempfile::TempDir;

const ISSUER: &str = "https://auth.example.test";
const PASSWORD: &str = "ValidPass123!";
const SETUP_SECRET: &str = "policy-test-setup-secret";

struct PolicyHarness {
    store: Arc<dyn QueryStore>,
    storage: Arc<HandlerStorage<MemoryStorage>>,
    core: IdpHandlerCore<MemoryStorage>,
    audit: Arc<MemoryAuditSink>,
    email: Arc<MemoryEmailSender>,
    provider_service: Arc<ProviderService<dyn QueryStore>>,
    ctx: Ctx,
    _dir: TempDir,
}

impl PolicyHarness {
    fn new(seed: u64) -> Self {
        let dir = tempfile::tempdir().expect("tempdir");
        let db_path = dir.path().join("policy.db");
        let clock = Arc::new(SimulatedClock::new(Duration::ZERO));
        clock.advance_wall(Duration::from_secs(1_700_000_000));
        let ctx = Ctx::fixed(Arc::clone(&clock) as Arc<dyn Clock>);
        ctx.store(foundation_testing::dst::simulated_env(&ctx, seed));

        let provider = crate::integration::turso_provider(db_path.to_str().expect("utf8").to_string());
        let store: Arc<dyn QueryStore> = Arc::new(provider);
        let storage = Arc::new(HandlerStorage::new(
            Arc::clone(&store),
            MemoryStorage::new(),
            ctx.clone(),
        ));
        let audit = Arc::new(MemoryAuditSink::new());
        let email = Arc::new(MemoryEmailSender::new());
        let provider_service: Arc<ProviderService<dyn QueryStore>> =
            Arc::new(ProviderService::new(
                Arc::clone(&store),
                ProviderCrypto::from_key_bytes([5u8; 32], "k1"),
                ctx.clone(),
            ));
        let config = Arc::new(
            IdpConfig::new(ISSUER.to_string(), &ctx)
                .expect("config")
                .with_dev_mode(true)
                .with_platform_setup_secret(SETUP_SECRET)
                .with_platform_owner_email("owner@platform.test"),
        );
        let core = IdpHandlerCore::new(config, Arc::clone(&storage), ctx.clone())
            .with_social_login_enabled(true)
            .with_audit_sink(Arc::clone(&audit) as Arc<dyn foundation_auth::server::services::AuditSink>)
            .with_email_sender(Arc::clone(&email) as Arc<dyn EmailSender>)
            .with_provider_service(Arc::clone(&provider_service));

        Self {
            store,
            storage,
            core,
            audit,
            email,
            provider_service,
            ctx,
            _dir: dir,
        }
    }

    async fn seed_user(&self, id: &str, email: &str) {
        let now = foundation_compact::time::unix_millis(self.ctx.clock().wall_now());
        let hash = hash_password(PASSWORD, &self.ctx).expect("hash password");
        let user = User {
            id: id.to_string(),
            email: email.to_string(),
            username: Some(id.to_string()),
            password_hash: Some(hash),
            email_verified: true,
            email_verified_at: Some(now),
            created_at: now,
            updated_at: now,
            metadata: None,
            failed_login_attempts: 0,
            locked_until: None,
            deleted_at: None,
        };
        storage::create_user(self.store.as_ref(), &user, &self.ctx)
            .await
            .expect("create user");
    }

    async fn create_session_cookie(&self, user_id: &str) -> String {
        let session_service = foundation_auth::server::services::SessionService::over_store(
            foundation_auth::shared::credential_store::KvCredentialStore::new(
                self.storage.cache.clone(),
            ),
            foundation_auth::shared::session::SessionConfig::default(),
            &self.core.config().session_key,
            self.ctx.clone(),
        )
        .expect("session service");
        let (_session, cookies) = session_service
            .create_session(user_id, None, Some("test-agent"))
            .await
            .expect("create session");
        cookies
            .iter()
            .find(|c| c.name == "session_token")
            .map(|c| format!("{}={}", c.name, c.value))
            .expect("session_token cookie")
    }

    async fn bootstrap_super_admin(&self, user_id: &str, email: &str) -> String {
        self.seed_user(user_id, email).await;
        let ownership = SqlOwnershipService::new(
            Arc::clone(&self.store),
            Arc::clone(&self.email) as Arc<dyn EmailSender>,
            self.ctx.clone(),
            SETUP_SECRET,
            email,
            OwnershipConfig::default(),
        );
        ownership
            .start_setup(UserId::new(user_id), SETUP_SECRET)
            .await
            .expect("start setup");
        let sent = self.email.sent();
        let last = sent.last().expect("setup email");
        let token = last
            .message
            .text
            .as_deref()
            .expect("text body")
            .lines()
            .find_map(|line| line.strip_prefix("Platform setup verification token: "))
            .map(str::trim)
            .expect("proof token");
        ownership
            .establish_owner(UserId::new(user_id), &Token::new(token))
            .await
            .expect("establish owner");
        self.create_session_cookie(user_id).await
    }

    async fn create_tenant(&self, sa_id: &str, id: &str, subdomain: &str, name: &str) {
        let roles = SqlTenantRoleService::new(Arc::clone(&self.store), self.ctx.clone());
        roles
            .create_tenant(&AccountId::new(sa_id), TenantId::new(id), subdomain, name)
            .await
            .expect("create tenant");
    }

    async fn appoint_owner(&self, sa_id: &str, tenant_id: &str, user_id: &str, email: &str) {
        self.seed_user(user_id, email).await;
        let roles = SqlTenantRoleService::new(Arc::clone(&self.store), self.ctx.clone());
        roles
            .appoint_tenant_owner(
                &AccountId::new(sa_id),
                &TenantId::new(tenant_id),
                &AccountId::new(user_id),
            )
            .await
            .expect("appoint owner");
    }

    async fn grant_role(&self, sa_id: &str, tenant_id: &str, user_id: &str, email: &str, role: Role) {
        self.seed_user(user_id, email).await;
        let roles = SqlTenantRoleService::new(Arc::clone(&self.store), self.ctx.clone());
        roles
            .grant_role(
                &AccountId::new(sa_id),
                &TenantId::new(tenant_id),
                &AccountId::new(user_id),
                role,
            )
            .await
            .expect("grant role");
    }

    fn delegated_service(&self) -> SqlDelegatedAdminService<dyn QueryStore> {
        SqlDelegatedAdminService::new(
            Arc::clone(&self.store),
            Arc::clone(&self.email) as Arc<dyn EmailSender>,
            self.ctx.clone(),
            InvitationConfig::default(),
        )
    }

    async fn seed_google_provider(&self) {
        let google = UpstreamProvider::google_with_issuer(
            "google-client-id",
            "https://accounts.example.test/google",
        );
        self.provider_service
            .create(google)
            .await
            .expect("create google");
        self.provider_service
            .set_secret("google", "google-client-secret")
            .await
            .expect("set google secret");
    }

    async fn seed_oauth_client(&self, id: &str) {
        let client = OAuthClient {
            id: id.to_string(),
            name: "Instance App".to_string(),
            client_secret_hash: "hash".to_string(),
            redirect_uris: vec!["https://app.example.test/cb".to_string()],
            grant_types: vec!["authorization_code".to_string()],
            scopes: vec!["openid".to_string()],
            allowed_audiences: Vec::new(),
            is_public: true,
            created_at: 1,
        };
        storage::store_oauth_client(self.store.as_ref(), &client)
            .await
            .expect("store oauth client");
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
            SendSafeBody::Bytes(serde_json::to_vec(json).expect("serialize body"))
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

    async fn dispatch_with_bearer(
        &self,
        method: SimpleMethod,
        path: &str,
        body: Option<&Value>,
        bearer: &str,
    ) -> Result<HandlerResponse, IdpError> {
        let mut headers: BTreeMap<SimpleHeader, Vec<String>> = BTreeMap::new();
        headers.insert(
            SimpleHeader::AUTHORIZATION,
            vec![format!("Bearer {bearer}")],
        );
        let send_body = body.map(|json| {
            headers.insert(
                SimpleHeader::CONTENT_TYPE,
                vec!["application/json".to_string()],
            );
            SendSafeBody::Bytes(serde_json::to_vec(json).expect("serialize body"))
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

fn find_method<'a>(policy: &'a Value, method: &str) -> &'a Value {
    policy["methods"]
        .as_array()
        .expect("methods array")
        .iter()
        .find(|item| item["method"] == method)
        .unwrap_or_else(|| panic!("missing method {method} in {policy}"))
}

#[valtron_test(threads = 4, timeout = 60000)]
async fn default_policy_enables_only_passkey_and_invite_only_registration() {
    let h = PolicyHarness::new(10);
    let sa_cookie = h.bootstrap_super_admin("sa-1", "owner@platform.test").await;
    h.create_tenant("sa-1", "acme", "acme", "Acme Corp").await;
    h.seed_oauth_client("inst-client").await;

    let admin_policy = h
        .dispatch(
            SimpleMethod::GET,
            "/api/auth/admin/security/sign-in-methods",
            None,
            Some(&sa_cookie),
        )
        .await
        .expect("admin get");
    assert_eq!(admin_policy.status, 200);
    assert_eq!(admin_policy.body["registration_mode"], "invite_only");
    assert_eq!(find_method(&admin_policy.body, "passkey")["enabled"], true);
    assert_eq!(
        find_method(&admin_policy.body, "passkey")["always_enabled"],
        true
    );
    assert_eq!(
        find_method(&admin_policy.body, "passkey")["configured"],
        true
    );
    for disabled in [
        "password",
        "email_magic_link",
        "email_otp",
        "google",
        "facebook",
        "x",
    ] {
        assert_eq!(find_method(&admin_policy.body, disabled)["enabled"], false);
        assert_eq!(
            find_method(&admin_policy.body, disabled)["always_enabled"],
            false
        );
    }
    assert_eq!(find_method(&admin_policy.body, "google")["configured"], false);

    // Configuring Google marks it configured without enabling it automatically.
    h.seed_google_provider().await;
    let after_provider = h
        .dispatch(
            SimpleMethod::GET,
            "/api/auth/admin/security/sign-in-methods",
            None,
            Some(&sa_cookie),
        )
        .await
        .expect("admin get after provider");
    assert_eq!(
        find_method(&after_provider.body, "google")["configured"],
        true
    );
    assert_eq!(
        find_method(&after_provider.body, "google")["enabled"],
        false
    );

    // Public discovery for instance returns only passkey and invite_only.
    let instance_disc = h
        .dispatch(SimpleMethod::GET, "/api/auth/sign-in-methods", None, None)
        .await
        .expect("instance discovery");
    assert_eq!(instance_disc.status, 200);
    assert_eq!(instance_disc.body["scope"], "instance");
    assert!(instance_disc.body["tenant"].is_null());
    assert_eq!(instance_disc.body["registration_mode"], "invite_only");
    assert_eq!(instance_disc.body["enabled_methods"], json!(["passkey"]));

    // Instance OAuth client discovery falls back to instance scope.
    let client_disc = h
        .dispatch(
            SimpleMethod::GET,
            "/api/auth/sign-in-methods?client_id=inst-client",
            None,
            None,
        )
        .await
        .expect("client discovery");
    assert_eq!(client_disc.status, 200);
    assert_eq!(client_disc.body["scope"], "instance");

    // Tenant discovery by slug returns branding summary and passkey only.
    let tenant_disc = h
        .dispatch(
            SimpleMethod::GET,
            "/api/auth/sign-in-methods?tenant=acme",
            None,
            None,
        )
        .await
        .expect("tenant discovery");
    assert_eq!(tenant_disc.status, 200);
    assert_eq!(tenant_disc.body["scope"], "tenant");
    assert_eq!(tenant_disc.body["tenant"]["id"], "acme");
    assert_eq!(tenant_disc.body["tenant"]["subdomain"], "acme");
    assert_eq!(tenant_disc.body["tenant"]["name"], "Acme Corp");
    assert_eq!(tenant_disc.body["registration_mode"], "invite_only");
    assert_eq!(tenant_disc.body["enabled_methods"], json!(["passkey"]));

    // Registering a tenant app enables discovery via client_id.
    h.delegated_service()
        .create_tenant_app(
            &TenantId::new("acme"),
            &UserId::new("sa-1"),
            TenantAppId::new("acme-web"),
            "Acme Web",
            vec!["https://acme.example.test/cb".to_string()],
        )
        .await
        .expect("create tenant app");
    let app_disc = h
        .dispatch(
            SimpleMethod::GET,
            "/api/auth/sign-in-methods?client_id=acme-web",
            None,
            None,
        )
        .await
        .expect("tenant app discovery");
    assert_eq!(app_disc.status, 200);
    assert_eq!(app_disc.body["scope"], "tenant");
    assert_eq!(app_disc.body["tenant"]["id"], "acme");

    // Unknown tenant or client returns 404; mismatched pair returns 400.
    let unknown_tenant = h
        .dispatch(
            SimpleMethod::GET,
            "/api/auth/sign-in-methods?tenant=missing",
            None,
            None,
        )
        .await
        .expect("unknown tenant");
    assert_eq!(unknown_tenant.status, 404);
    let unknown_client = h
        .dispatch(
            SimpleMethod::GET,
            "/api/auth/sign-in-methods?client_id=missing",
            None,
            None,
        )
        .await
        .expect("unknown client");
    assert_eq!(unknown_client.status, 404);

    h.create_tenant("sa-1", "beta", "beta", "Beta Inc").await;
    let mismatch = h
        .dispatch(
            SimpleMethod::GET,
            "/api/auth/sign-in-methods?tenant=beta&client_id=acme-web",
            None,
            None,
        )
        .await
        .expect("mismatch");
    assert_eq!(mismatch.status, 400);
    assert_eq!(mismatch.body["error"], "tenant_client_mismatch");
}

#[valtron_test(threads = 4, timeout = 60000)]
async fn invariants_for_passkey_instance_superset_and_registration_mode_are_enforced() {
    let h = PolicyHarness::new(11);
    let sa_cookie = h.bootstrap_super_admin("sa-1", "owner@platform.test").await;
    h.create_tenant("sa-1", "acme", "acme", "Acme Corp").await;
    h.appoint_owner("sa-1", "acme", "owner-1", "owner@acme.test")
        .await;
    let owner_cookie = h.create_session_cookie("owner-1").await;

    // Cannot disable passkey at instance level.
    let disable_inst_passkey = h
        .dispatch(
            SimpleMethod::PUT,
            "/api/auth/admin/security/sign-in-methods",
            Some(&json!({ "methods": { "passkey": false } })),
            Some(&sa_cookie),
        )
        .await
        .expect("disable instance passkey");
    assert_eq!(disable_inst_passkey.status, 400);
    assert_eq!(disable_inst_passkey.body["error"], "passkey_always_enabled");

    // Unknown method slug rejected with 400.
    let unknown_method = h
        .dispatch(
            SimpleMethod::PUT,
            "/api/auth/admin/security/sign-in-methods",
            Some(&json!({ "methods": { "sms": true } })),
            Some(&sa_cookie),
        )
        .await
        .expect("unknown method");
    assert_eq!(unknown_method.status, 400);
    assert_eq!(unknown_method.body["error"], "unknown_sign_in_method");

    // Tenant cannot disable passkey.
    let disable_tenant_passkey = h
        .dispatch(
            SimpleMethod::PUT,
            "/api/auth/tenants/acme/sign-in-methods",
            Some(&json!({ "methods": { "passkey": false } })),
            Some(&owner_cookie),
        )
        .await
        .expect("disable tenant passkey");
    assert_eq!(disable_tenant_passkey.status, 400);
    assert_eq!(
        disable_tenant_passkey.body["error"],
        "passkey_always_enabled"
    );

    // Tenant cannot enable an instance-disabled method.
    let enable_superset = h
        .dispatch(
            SimpleMethod::PUT,
            "/api/auth/tenants/acme/sign-in-methods",
            Some(&json!({ "methods": { "password": true } })),
            Some(&owner_cookie),
        )
        .await
        .expect("enable instance-disabled method");
    assert_eq!(enable_superset.status, 400);
    assert_eq!(
        enable_superset.body["error"],
        "sign_in_method_not_enabled_on_instance"
    );

    // Tenant cannot set registration_mode = open while instance is invite_only.
    let open_reg = h
        .dispatch(
            SimpleMethod::PUT,
            "/api/auth/tenants/acme/sign-in-methods",
            Some(&json!({ "registration_mode": "open" })),
            Some(&owner_cookie),
        )
        .await
        .expect("open registration denied");
    assert_eq!(open_reg.status, 400);
    assert_eq!(open_reg.body["error"], "registration_open_not_allowed");

    // SuperAdmin enables password + google and open registration.
    let inst_on = h
        .dispatch(
            SimpleMethod::PUT,
            "/api/auth/admin/security/sign-in-methods",
            Some(&json!({
                "registration_mode": "open",
                "methods": { "password": true, "google": true }
            })),
            Some(&sa_cookie),
        )
        .await
        .expect("enable instance password and google");
    assert_eq!(inst_on.status, 200);
    assert_eq!(inst_on.body["registration_mode"], "open");

    // Tenant owner enables password + open registration.
    let tenant_on = h
        .dispatch(
            SimpleMethod::PUT,
            "/api/auth/tenants/acme/sign-in-methods",
            Some(&json!({
                "registration_mode": "open",
                "methods": { "password": true }
            })),
            Some(&owner_cookie),
        )
        .await
        .expect("enable tenant password");
    assert_eq!(tenant_on.status, 200);
    assert_eq!(tenant_on.body["registration_mode"], "open");
    assert_eq!(
        find_method(&tenant_on.body, "password")["effective_enabled"],
        true
    );
    assert_eq!(
        find_method(&tenant_on.body, "google")["tenant_enabled"],
        false
    );
    assert_eq!(
        find_method(&tenant_on.body, "google")["instance_enabled"],
        true
    );
    assert_eq!(
        find_method(&tenant_on.body, "google")["effective_enabled"],
        false
    );

    // Instance disabling password and switching back to invite_only cascades cleanly.
    let inst_off = h
        .dispatch(
            SimpleMethod::PUT,
            "/api/auth/admin/security/sign-in-methods",
            Some(&json!({
                "registration_mode": "invite_only",
                "methods": { "password": false }
            })),
            Some(&sa_cookie),
        )
        .await
        .expect("disable instance password");
    assert_eq!(inst_off.status, 200);

    let tenant_after = h
        .dispatch(
            SimpleMethod::GET,
            "/api/auth/tenants/acme/sign-in-methods",
            None,
            Some(&owner_cookie),
        )
        .await
        .expect("get tenant after cascade");
    assert_eq!(tenant_after.status, 200);
    assert_eq!(tenant_after.body["registration_mode"], "invite_only");
    assert_eq!(tenant_after.body["tenant_registration_mode"], "open");
    assert_eq!(
        tenant_after.body["instance_registration_mode"],
        "invite_only"
    );
    assert_eq!(
        find_method(&tenant_after.body, "password")["tenant_enabled"],
        true
    );
    assert_eq!(
        find_method(&tenant_after.body, "password")["instance_enabled"],
        false
    );
    assert_eq!(
        find_method(&tenant_after.body, "password")["effective_enabled"],
        false
    );
    assert_eq!(
        find_method(&tenant_after.body, "passkey")["effective_enabled"],
        true
    );

    // Audit records captured both instance and tenant mutations.
    let audits = h.audit.records();
    assert!(audits
        .iter()
        .any(|r| r.action == "security.sign_in_methods_update" && r.outcome == AuditOutcome::Succeeded));
    assert!(audits
        .iter()
        .any(|r| r.action == "tenant.sign_in_methods_update" && r.outcome == AuditOutcome::Succeeded));
}

#[valtron_test(threads = 4, timeout = 60000)]
async fn authorization_enforces_roles_delegated_scope_and_local_cedar_forbid() {
    let h = PolicyHarness::new(12);
    let sa_cookie = h.bootstrap_super_admin("sa-1", "owner@platform.test").await;
    h.create_tenant("sa-1", "acme", "acme", "Acme Corp").await;
    h.create_tenant("sa-1", "beta", "beta", "Beta Inc").await;
    h.grant_role(
        "sa-1",
        "acme",
        "admin-1",
        "admin@acme.test",
        Role::Administrator,
    )
    .await;
    h.grant_role(
        "sa-1",
        "acme",
        "member-1",
        "member@acme.test",
        Role::OrdinaryMember,
    )
    .await;
    h.seed_user("del-1", "delegated@platform.test").await;
    h.delegated_service()
        .grant_delegated_admin(
            &UserId::new("sa-1"),
            &UserId::new("del-1"),
            DelegatedScope::Tenants(vec![TenantId::new("acme")]),
        )
        .await
        .expect("grant delegated");
    h.seed_user("del-all", "delegated-all@platform.test").await;
    h.delegated_service()
        .grant_delegated_admin(
            &UserId::new("sa-1"),
            &UserId::new("del-all"),
            DelegatedScope::AllTenants,
        )
        .await
        .expect("grant all-tenants delegated");

    let admin_cookie = h.create_session_cookie("admin-1").await;
    let member_cookie = h.create_session_cookie("member-1").await;
    let del_cookie = h.create_session_cookie("del-1").await;
    let del_all_cookie = h.create_session_cookie("del-all").await;

    // Anonymous gets 401.
    assert!(h
        .dispatch(
            SimpleMethod::GET,
            "/api/auth/admin/security/sign-in-methods",
            None,
            None,
        )
        .await
        .unwrap_err()
        .to_string()
        .starts_with("Unauthorized"));
    assert!(matches!(
        h.dispatch(
            SimpleMethod::GET,
            "/api/auth/tenants/acme/sign-in-methods",
            None,
            None,
        )
        .await,
        Err(IdpError::Unauthorized(_))
    ));

    // Ordinary member gets 403 on admin and tenant endpoints.
    assert!(matches!(
        h.dispatch(
            SimpleMethod::GET,
            "/api/auth/admin/security/sign-in-methods",
            None,
            Some(&member_cookie),
        )
        .await,
        Err(IdpError::Forbidden(_))
    ));
    assert!(matches!(
        h.dispatch(
            SimpleMethod::PUT,
            "/api/auth/tenants/acme/sign-in-methods",
            Some(&json!({ "methods": { "password": false } })),
            Some(&member_cookie),
        )
        .await,
        Err(IdpError::Forbidden(_))
    ));

    // DelegatedAdmin (even all_tenants) gets 403 on instance endpoints.
    assert!(matches!(
        h.dispatch(
            SimpleMethod::GET,
            "/api/auth/admin/security/sign-in-methods",
            None,
            Some(&del_all_cookie),
        )
        .await,
        Err(IdpError::Forbidden(_))
    ));

    // Bearer tokens are forbidden.
    let now = foundation_compact::time::unix_seconds(h.ctx.clock().wall_now());
    let bearer = h
        .core
        .config()
        .signing_key
        .sign_claims(
            &json!({
                "iss": ISSUER,
                "sub": "sa-1",
                "aud": "app",
                "exp": now + 3600,
                "iat": now,
                "scope": "openid",
                "client_id": "app",
            }),
            &h.ctx,
        )
        .expect("sign bearer");
    assert!(matches!(
        h.dispatch_with_bearer(
            SimpleMethod::GET,
            "/api/auth/admin/security/sign-in-methods",
            None,
            &bearer,
        )
        .await,
        Err(IdpError::Forbidden(_))
    ));

    // Tenant admin and in-scope DelegatedAdmin succeed on acme; out-of-scope fails on beta.
    assert_eq!(
        h.dispatch(
            SimpleMethod::GET,
            "/api/auth/tenants/acme/sign-in-methods",
            None,
            Some(&admin_cookie),
        )
        .await
        .expect("tenant admin get")
        .status,
        200
    );
    assert_eq!(
        h.dispatch(
            SimpleMethod::GET,
            "/api/auth/tenants/acme/sign-in-methods",
            None,
            Some(&del_cookie),
        )
        .await
        .expect("in-scope delegated get")
        .status,
        200
    );
    assert!(matches!(
        h.dispatch(
            SimpleMethod::GET,
            "/api/auth/tenants/beta/sign-in-methods",
            None,
            Some(&del_cookie),
        )
        .await,
        Err(IdpError::Forbidden(_))
    ));

    // Tenant local Cedar forbid blocks DelegatedAdmin on manage_sign_in_methods.
    h.delegated_service()
        .set_tenant_local_rules(
            &TenantId::new("acme"),
            &UserId::new("sa-1"),
            "forbid(principal == User::\"del-1\", action == Action::\"manage_sign_in_methods\", resource == Tenant::\"acme\");",
        )
        .await
        .expect("set local rule");
    assert!(matches!(
        h.dispatch(
            SimpleMethod::PUT,
            "/api/auth/tenants/acme/sign-in-methods",
            Some(&json!({ "methods": { "password": false } })),
            Some(&del_cookie),
        )
        .await,
        Err(IdpError::Forbidden(_))
    ));

    // SuperAdmin remains allowed even with local forbid targeting del-1.
    assert_eq!(
        h.dispatch(
            SimpleMethod::PUT,
            "/api/auth/tenants/acme/sign-in-methods",
            Some(&json!({ "methods": { "password": false } })),
            Some(&sa_cookie),
        )
        .await
        .expect("super admin put")
        .status,
        200
    );
}

#[valtron_test(threads = 4, timeout = 60000)]
async fn runtime_enforcement_blocks_disabled_methods_and_invite_only_registration() {
    let h = PolicyHarness::new(13);
    let sa_cookie = h.bootstrap_super_admin("sa-1", "owner@platform.test").await;
    h.seed_google_provider().await;
    h.create_tenant("sa-1", "acme", "acme", "Acme Corp").await;
    h.create_tenant("sa-1", "beta", "beta", "Beta Inc").await;
    h.seed_user("alice", "alice@example.test").await;

    // Default fresh instance rejects public self-registration.
    for path in ["/auth/v1/users/register", "/auth/v1/dev/register"] {
        let resp = h
            .dispatch(
                SimpleMethod::POST,
                path,
                Some(&json!({
                    "email": "new@example.test",
                    "password": PASSWORD,
                    "preferred_username": "newuser",
                })),
                None,
            )
            .await
            .expect("register blocked");
        assert_eq!(resp.status, 403, "{path}");
        assert_eq!(resp.body["error"], "registration_invite_only", "{path}");
    }

    // Default fresh instance blocks all six optional sign-in methods.
    let disabled_cases = [
        (
            SimpleMethod::POST,
            "/auth/v1/oidc/authorize",
            Some(json!({ "email": "alice@example.test", "password": PASSWORD })),
        ),
        (
            SimpleMethod::POST,
            "/auth/v1/magic-link/request",
            Some(json!({ "email": "alice@example.test" })),
        ),
        (
            SimpleMethod::POST,
            "/auth/v1/magic-link/verify",
            Some(json!({ "token": "tok" })),
        ),
        (
            SimpleMethod::GET,
            "/auth/v1/magic-link/verify?token=tok",
            None,
        ),
        (
            SimpleMethod::POST,
            "/auth/v1/email-otp/request",
            Some(json!({ "email": "alice@example.test" })),
        ),
        (
            SimpleMethod::POST,
            "/auth/v1/email-otp/verify",
            Some(json!({ "email": "alice@example.test", "code": "123456" })),
        ),
        (
            SimpleMethod::GET,
            "/auth/v1/social/google/authorize",
            None,
        ),
        (
            SimpleMethod::GET,
            "/auth/v1/social/facebook/authorize",
            None,
        ),
        (SimpleMethod::GET, "/auth/v1/social/x/authorize", None),
        (
            SimpleMethod::GET,
            "/auth/v1/social/twitter/authorize",
            None,
        ),
    ];
    for (method, path, body) in disabled_cases {
        let resp = h
            .dispatch(method, path, body.as_ref(), None)
            .await
            .unwrap_or_else(|e| panic!("unexpected error on {path}: {e}"));
        assert_eq!(resp.status, 403, "{path}: {}", resp.body);
        assert_eq!(resp.body["error"], "sign_in_method_disabled", "{path}");
    }

    // Social discovery hides disabled Google provider.
    let providers = h
        .dispatch(SimpleMethod::GET, "/auth/v1/social/providers", None, None)
        .await
        .expect("social providers");
    assert_eq!(providers.status, 200);
    assert_eq!(providers.body["providers"], json!([]));

    // Passkey login start is NOT blocked by sign_in_method_disabled.
    let passkey_res = h
        .dispatch(
            SimpleMethod::POST,
            "/auth/v1/passkey/login/start",
            Some(&json!({ "email": "alice@example.test" })),
            None,
        )
        .await;
    if let Ok(resp) = passkey_res {
        assert_ne!(resp.body["error"], "sign_in_method_disabled");
    }

    // Invitation activation still succeeds while registration_mode is invite_only.
    h.appoint_owner("sa-1", "acme", "acme-owner", "acme-owner@example.test")
        .await;
    let inv_svc = SqlMemberManagementService::new(
        Arc::clone(&h.store),
        Arc::clone(&h.email) as Arc<dyn EmailSender>,
        h.ctx.clone(),
        InvitationConfig::default(),
    );
    let invitation = inv_svc
        .invite_member(
            &TenantId::new("acme"),
            &AccountId::new("acme-owner"),
            EmailAddress::new("invitee@example.test"),
            Some(Role::OrdinaryMember),
        )
        .await
        .expect("invite member");
    let proof_mail = h.email.sent();
    let proof = proof_mail
        .last()
        .and_then(|m| m.message.text.as_deref())
        .and_then(|t| {
            t.lines()
                .find_map(|l| l.strip_prefix("Mailbox proof: ").map(str::trim))
        })
        .expect("invitation proof token")
        .to_string();
    let accept = h
        .dispatch(
            SimpleMethod::POST,
            "/auth/v1/tenants/acme/invitations/accept",
            Some(&json!({ "invitation_id": invitation.id.as_str(), "proof": proof })),
            None,
        )
        .await
        .expect("accept invitation");
    assert_eq!(accept.status, 200, "{}", accept.body);
    let acct_id = accept.body["account_id"].as_str().expect("account_id");
    let activate = h
        .dispatch(
            SimpleMethod::POST,
            "/auth/v1/tenants/acme/invitations/activate",
            Some(&json!({ "account_id": acct_id, "password": PASSWORD })),
            None,
        )
        .await
        .expect("activate invitation");
    assert_eq!(activate.status, 200, "{}", activate.body);

    // Enable password, google, and open registration at instance level and for beta only.
    assert_eq!(
        h.dispatch(
            SimpleMethod::PUT,
            "/api/auth/admin/security/sign-in-methods",
            Some(&json!({
                "registration_mode": "open",
                "methods": { "password": true, "google": true }
            })),
            Some(&sa_cookie),
        )
        .await
        .expect("enable instance")
        .status,
        200
    );
    assert_eq!(
        h.dispatch(
            SimpleMethod::PUT,
            "/api/auth/tenants/beta/sign-in-methods",
            Some(&json!({
                "registration_mode": "open",
                "methods": { "password": true, "google": true }
            })),
            Some(&sa_cookie),
        )
        .await
        .expect("enable beta")
        .status,
        200
    );

    // Acme still blocks password, google, and self-registration.
    let acme_login = h
        .dispatch(
            SimpleMethod::POST,
            "/auth/v1/oidc/authorize?tenant=acme",
            Some(&json!({ "email": "alice@example.test", "password": PASSWORD })),
            None,
        )
        .await
        .expect("acme login");
    assert_eq!(acme_login.status, 403);
    assert_eq!(acme_login.body["error"], "sign_in_method_disabled");

    let acme_reg = h
        .dispatch(
            SimpleMethod::POST,
            "/auth/v1/users/register?tenant=acme",
            Some(&json!({
                "email": "acme-self@example.test",
                "password": PASSWORD,
                "preferred_username": "acmeself",
            })),
            None,
        )
        .await
        .expect("acme register");
    assert_eq!(acme_reg.status, 403);
    assert_eq!(acme_reg.body["error"], "registration_invite_only");

    // Beta permits password login and lists Google in social providers; acme does not.
    let beta_login = h
        .dispatch(
            SimpleMethod::POST,
            "/auth/v1/oidc/authorize?tenant=beta",
            Some(&json!({ "email": "alice@example.test", "password": PASSWORD })),
            None,
        )
        .await
        .expect("beta login");
    assert_eq!(beta_login.status, 202, "{}", beta_login.body);

    let acme_providers = h
        .dispatch(
            SimpleMethod::GET,
            "/auth/v1/social/providers?tenant=acme",
            None,
            None,
        )
        .await
        .expect("acme providers");
    assert_eq!(acme_providers.body["providers"], json!([]));

    let beta_providers = h
        .dispatch(
            SimpleMethod::GET,
            "/auth/v1/social/providers?tenant=beta",
            None,
            None,
        )
        .await
        .expect("beta providers");
    assert_eq!(beta_providers.body["providers"].as_array().unwrap().len(), 1);
    assert_eq!(beta_providers.body["providers"][0]["id"], "google");

    // Direct social callback enforces the tenant captured on the pending session.
    let pending_store = PendingSignInStore::new(h.storage.cache.clone());
    let session = UpstreamAuthSession::new(
        "state-acme-google".to_string(),
        "google".to_string(),
        Some("verifier".to_string()),
        Some("nonce".to_string()),
        Some("/".to_string()),
        600,
        &h.ctx,
    )
    .with_tenant_id("acme");
    pending_store
        .insert(&session)
        .await
        .expect("insert pending social session");
    let cb = h
        .dispatch(
            SimpleMethod::GET,
            "/auth/v1/social/google/callback?code=abc&state=state-acme-google",
            None,
            None,
        )
        .await
        .expect("social callback blocked");
    assert_eq!(cb.status, 403);
    assert_eq!(cb.body["error"], "sign_in_method_disabled");
}
