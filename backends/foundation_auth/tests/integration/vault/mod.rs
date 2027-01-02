//! Integration tests for two-panel sign-in policy, write-only vaults, and
//! per-tenant social provider credential synchronization.

use std::sync::Arc;
use std::time::Duration;

use foundation_auth::company_access::{
    AccountId, Role, SqlTenantRoleService, TenantId, TenantRoleService,
};
use foundation_auth::delegated_admin::{DelegatedAdminService, DelegatedScope, SqlDelegatedAdminService};
use foundation_auth::manage_company_members::InvitationConfig;
use foundation_auth::ownership::{OwnershipConfig, OwnershipService, SqlOwnershipService, Token, UserId};
use foundation_auth::server::config::TotpKeyRing;
use foundation_auth::server::handlers::{HandlerResponse, IdpError, IdpHandlerCore};
use foundation_auth::server::models::{User, VaultScope, MASKED_SECRET_VALUE};
use foundation_auth::server::services::{hash_password, AuditOutcome, AuthVaultService, MemoryAuditSink};
use foundation_auth::server::storage::{self, HandlerStorage};
use foundation_auth::server::IdpConfig;
use foundation_context::{Clock, Ctx};
use foundation_core::valtron::{valtron_test, SimulatedClock};
use foundation_db::{DataValue, MemoryStorage, QueryStore};
use foundation_email::{EmailSender, MemoryEmailSender};
use foundation_http::{SimpleIncomingRequest, SimpleMethod};
use foundation_netio::http::Uri;
use foundation_netio::netcap::ConnectionContext;
use foundation_netio::shared::http::{Proto, SendSafeBody, SimpleHeader, SimpleUrl};
use futures_lite::StreamExt;
use serde_json::{json, Value};
use tempfile::TempDir;

const ISSUER: &str = "https://auth.example.test";
const PASSWORD: &str = "ValidPass123!";
const SETUP_SECRET: &str = "vault-test-setup-secret";

struct VaultHarness {
    store: Arc<dyn QueryStore>,
    storage: Arc<HandlerStorage<MemoryStorage>>,
    core: IdpHandlerCore<MemoryStorage>,
    audit: Arc<MemoryAuditSink>,
    email: Arc<MemoryEmailSender>,
    ctx: Ctx,
    _dir: TempDir,
}

impl VaultHarness {
    fn new(seed: u64, with_vault_key: bool) -> Self {
        let dir = tempfile::tempdir().expect("tempdir");
        let db_path = dir.path().join("vault.db");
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
        let mut config = IdpConfig::new(ISSUER.to_string(), &ctx)
            .expect("config")
            .with_platform_setup_secret(SETUP_SECRET)
            .with_platform_owner_email("owner@platform.test");
        if with_vault_key {
            config = config.with_vault_keys(TotpKeyRing::new("v1", [9u8; 32]));
        }
        let core = IdpHandlerCore::new(Arc::new(config), Arc::clone(&storage), ctx.clone())
            .with_social_login_enabled(true)
            .with_audit_sink(Arc::clone(&audit) as Arc<dyn foundation_auth::server::services::AuditSink>)
            .with_email_sender(Arc::clone(&email) as Arc<dyn EmailSender>);

        Self {
            store,
            storage,
            core,
            audit,
            email,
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

    async fn dispatch(
        &self,
        method: SimpleMethod,
        path: &str,
        body: Option<&Value>,
        cookie: Option<&str>,
    ) -> Result<HandlerResponse, IdpError> {
        let mut headers = std::collections::BTreeMap::new();
        headers.insert(SimpleHeader::ORIGIN, vec![ISSUER.to_string()]);
        if let Some(c) = cookie {
            headers.insert(SimpleHeader::COOKIE, vec![c.to_string()]);
        }
        let body = body.map(|v| SendSafeBody::Text(serde_json::to_string(v).expect("json")));
        let req = SimpleIncomingRequest {
            proto: Proto::HTTP11,
            request_uri: Uri::parse(path).expect("uri"),
            request_url: SimpleUrl::url_with_query(path),
            body,
            body_readiness: None,
            headers,
            method,
            extensions: None,
            connection: Arc::new(ConnectionContext::default()),
        };
        self.core.dispatch(&self.ctx, &req).await
    }

    fn vault_service(&self) -> AuthVaultService {
        AuthVaultService::new(
            Arc::clone(&self.store),
            self.core.config().vault_keys.clone(),
            self.ctx.clone(),
        )
    }
}

fn find_panel_method<'a>(list: &'a Value, method: &str) -> &'a Value {
    list.as_array()
        .expect("method array")
        .iter()
        .find(|entry| entry["method"] == method)
        .unwrap_or_else(|| panic!("method {method} missing from {list}"))
}

#[valtron_test(threads = 4, timeout = 60000)]
async fn super_admin_views_all_vaults_and_tenant_users_are_strictly_scoped() {
    let h = VaultHarness::new(21, true);
    let sa_cookie = h.bootstrap_super_admin("sa-1", "owner@platform.test").await;
    h.create_tenant("sa-1", "acme", "acme", "Acme Corp").await;
    h.create_tenant("sa-1", "beta", "beta", "Beta Inc").await;
    h.appoint_owner("sa-1", "acme", "acme-owner", "owner@acme.test")
        .await;
    h.appoint_owner("sa-1", "beta", "beta-owner", "owner@beta.test")
        .await;
    h.grant_role("sa-1", "acme", "acme-admin", "admin@acme.test", Role::Administrator)
        .await;
    h.grant_role(
        "sa-1",
        "acme",
        "acme-member",
        "member@acme.test",
        Role::OrdinaryMember,
    )
    .await;
    h.seed_user("del-unscoped", "del-unscoped@platform.test").await;
    h.delegated_service()
        .grant_delegated_admin(
            &UserId::new("sa-1"),
            &UserId::new("del-unscoped"),
            DelegatedScope::AllTenants,
        )
        .await
        .expect("grant unscoped delegated admin");
    h.seed_user("del-reader", "del-reader@platform.test").await;
    h.delegated_service()
        .grant_delegated_admin(
            &UserId::new("sa-1"),
            &UserId::new("del-reader"),
            DelegatedScope::Tenants(vec![TenantId::new("acme")]),
        )
        .await
        .expect("grant read-vault delegated admin");
    h.seed_user("del-manager", "del-manager@platform.test").await;
    h.delegated_service()
        .grant_delegated_admin(
            &UserId::new("sa-1"),
            &UserId::new("del-manager"),
            DelegatedScope::Tenants(vec![TenantId::new("acme")]),
        )
        .await
        .expect("grant manage-vault delegated admin");
    h.delegated_service()
        .set_tenant_local_rules(
            &TenantId::new("acme"),
            &UserId::new("sa-1"),
            "permit(principal == User::\"del-reader\", action == Action::\"read_vault\", resource == Tenant::\"acme\");\n\
             permit(principal == User::\"del-manager\", action == Action::\"manage_vault\", resource == Tenant::\"acme\");",
        )
        .await
        .expect("set acme vault cedar rules");

    let acme_owner_cookie = h.create_session_cookie("acme-owner").await;
    let acme_admin_cookie = h.create_session_cookie("acme-admin").await;
    let acme_member_cookie = h.create_session_cookie("acme-member").await;
    let beta_owner_cookie = h.create_session_cookie("beta-owner").await;
    let del_unscoped_cookie = h.create_session_cookie("del-unscoped").await;
    let del_reader_cookie = h.create_session_cookie("del-reader").await;
    let del_manager_cookie = h.create_session_cookie("del-manager").await;

    let platform_secret = "super-secret-platform-999";
    let acme_secret = "acme-oauth-secret-888";
    let acme_secret_rotated = "acme-oauth-secret-888-v2";
    let beta_secret = "beta-oauth-secret-777";

    // Write secrets to platform, acme, and beta vaults via authorized actors.
    let w_plat = h
        .dispatch(
            SimpleMethod::POST,
            "/api/auth/admin/vault",
            Some(&json!({
                "key": "SMTP_PASSWORD",
                "value": platform_secret,
                "category": "email"
            })),
            Some(&sa_cookie),
        )
        .await
        .expect("write platform secret");
    assert_eq!(w_plat.status, 200);
    assert_eq!(w_plat.body["vault_scope"], "platform");
    assert_eq!(w_plat.body["masked_value"], MASKED_SECRET_VALUE);
    assert_eq!(w_plat.body["status"], "active");
    assert!(!w_plat.body.to_string().contains(platform_secret));

    // Assigned DelegatedAdmin with manage_vault can write and rotate acme's vault.
    let w_acme = h
        .dispatch(
            SimpleMethod::POST,
            "/api/auth/tenants/acme/vault",
            Some(&json!({
                "key": "WEBHOOK_SIGNING_KEY",
                "value": acme_secret,
                "category": "webhook"
            })),
            Some(&del_manager_cookie),
        )
        .await
        .expect("delegated manager write acme secret");
    assert_eq!(w_acme.status, 200);
    assert_eq!(w_acme.body["vault_scope"], "tenant:acme");
    assert_eq!(w_acme.body["version"], 1);
    assert_eq!(w_acme.body["status"], "active");
    assert!(!w_acme.body.to_string().contains(acme_secret));

    let r_acme = h
        .dispatch(
            SimpleMethod::PUT,
            "/api/auth/tenants/acme/vault/WEBHOOK_SIGNING_KEY",
            Some(&json!({ "value": acme_secret_rotated })),
            Some(&del_manager_cookie),
        )
        .await
        .expect("delegated manager rotate acme secret");
    assert_eq!(r_acme.status, 200);
    assert_eq!(r_acme.body["version"], 2);
    assert_eq!(r_acme.body["status"], "rotated");
    assert!(!r_acme.body.to_string().contains(acme_secret_rotated));

    // SuperAdmin can write beta's vault directly.
    let w_beta = h
        .dispatch(
            SimpleMethod::POST,
            "/api/auth/tenants/beta/vault",
            Some(&json!({
                "key": "STRIPE_SECRET_KEY",
                "value": beta_secret,
                "category": "billing"
            })),
            Some(&sa_cookie),
        )
        .await
        .expect("superadmin write beta secret");
    assert_eq!(w_beta.status, 200);
    assert!(!w_beta.body.to_string().contains(beta_secret));

    // SuperAdmin can list all vaults without exposing any raw secret value.
    let all_vaults = h
        .dispatch(
            SimpleMethod::GET,
            "/api/auth/admin/vaults",
            None,
            Some(&sa_cookie),
        )
        .await
        .expect("admin list all vaults");
    assert_eq!(all_vaults.status, 200);
    let all_text = all_vaults.body.to_string();
    for secret in [platform_secret, acme_secret, acme_secret_rotated, beta_secret] {
        assert!(!all_text.contains(secret), "raw secret leaked in all vaults");
    }
    let vaults = all_vaults.body["vaults"].as_array().expect("vaults array");
    assert_eq!(vaults.len(), 3);
    assert_eq!(vaults[0]["vault_scope"], "platform");
    assert_eq!(vaults[0]["item_count"], 1);
    assert_eq!(vaults[1]["vault_scope"], "tenant:acme");
    assert_eq!(vaults[1]["item_count"], 1);
    assert_eq!(vaults[1]["secrets"][0]["masked_value"], MASKED_SECRET_VALUE);
    assert_eq!(vaults[2]["vault_scope"], "tenant:beta");
    assert_eq!(vaults[2]["item_count"], 1);

    // Every non-SuperAdmin role receives 403 on all-vaults and platform vault routes.
    for cookie in [
        &del_unscoped_cookie,
        &del_reader_cookie,
        &del_manager_cookie,
        &acme_owner_cookie,
        &acme_admin_cookie,
        &acme_member_cookie,
        &beta_owner_cookie,
    ] {
        assert!(matches!(
            h.dispatch(SimpleMethod::GET, "/api/auth/admin/vaults", None, Some(cookie))
                .await,
            Err(IdpError::Forbidden(_))
        ));
        assert!(matches!(
            h.dispatch(SimpleMethod::GET, "/api/auth/admin/vault", None, Some(cookie))
                .await,
            Err(IdpError::Forbidden(_))
        ));
        assert!(matches!(
            h.dispatch(
                SimpleMethod::GET,
                "/api/auth/admin/vault/SMTP_PASSWORD",
                None,
                Some(cookie),
            )
            .await,
            Err(IdpError::Forbidden(_))
        ));
    }

    // TenantOwner, tenant Administrator, OrdinaryMember, and unscoped DelegatedAdmin
    // MUST receive 403 on direct tenant vault endpoints.
    for cookie in [
        &acme_owner_cookie,
        &acme_admin_cookie,
        &acme_member_cookie,
        &beta_owner_cookie,
        &del_unscoped_cookie,
    ] {
        assert!(matches!(
            h.dispatch(
                SimpleMethod::GET,
                "/api/auth/tenants/acme/vault",
                None,
                Some(cookie),
            )
            .await,
            Err(IdpError::Forbidden(_))
        ));
        assert!(matches!(
            h.dispatch(
                SimpleMethod::POST,
                "/api/auth/tenants/acme/vault",
                Some(&json!({ "key": "DENIED_KEY", "value": "denied" })),
                Some(cookie),
            )
            .await,
            Err(IdpError::Forbidden(_))
        ));
    }

    // DelegatedAdmin with read_vault can read acme metadata only, and cannot write or cross tenants.
    let reader_list = h
        .dispatch(
            SimpleMethod::GET,
            "/api/auth/tenants/acme/vault",
            None,
            Some(&del_reader_cookie),
        )
        .await
        .expect("delegated reader list acme vault");
    assert_eq!(reader_list.status, 200);
    assert_eq!(reader_list.body["vault_scope"], "tenant:acme");
    assert_eq!(reader_list.body["item_count"], 1);
    assert_eq!(reader_list.body["secrets"][0]["key"], "WEBHOOK_SIGNING_KEY");
    assert_eq!(
        reader_list.body["secrets"][0]["masked_value"],
        MASKED_SECRET_VALUE
    );
    assert!(!reader_list.body.to_string().contains(acme_secret_rotated));

    assert!(matches!(
        h.dispatch(
            SimpleMethod::POST,
            "/api/auth/tenants/acme/vault",
            Some(&json!({ "key": "READER_DENIED", "value": "denied" })),
            Some(&del_reader_cookie),
        )
        .await,
        Err(IdpError::Forbidden(_))
    ));
    assert!(matches!(
        h.dispatch(
            SimpleMethod::GET,
            "/api/auth/tenants/beta/vault",
            None,
            Some(&del_manager_cookie),
        )
        .await,
        Err(IdpError::Forbidden(_))
    ));
    assert!(matches!(
        h.dispatch(
            SimpleMethod::GET,
            "/api/auth/tenants/acme/vault?scope=platform",
            None,
            Some(&del_manager_cookie),
        )
        .await,
        Err(IdpError::Forbidden(_))
    ));
    assert!(matches!(
        h.dispatch(
            SimpleMethod::GET,
            "/api/auth/tenants/acme/vault?scope=tenant:beta",
            None,
            Some(&del_manager_cookie),
        )
        .await,
        Err(IdpError::Forbidden(_))
    ));

    // Verify ciphertext in SQL never stores plaintext and fails decryption if copied across scopes.
    let mut stream = h
        .store
        .query(
            "SELECT sealed_blob_json, version FROM vault_secrets WHERE vault_scope = 'tenant:acme' AND secret_key = 'WEBHOOK_SIGNING_KEY'",
            &[],
        )
        .await
        .expect("query sealed blob");
    let row = stream
        .next()
        .await
        .expect("row present")
        .expect("row ok");
    let sealed_blob: String = row.get_by_name("sealed_blob_json").expect("blob");
    let version: i64 = row.get_by_name("version").expect("version");
    drop(stream);
    assert!(!sealed_blob.contains(acme_secret_rotated));

    h.store
        .execute(
            "INSERT INTO vault_secrets (vault_scope, secret_key, category, sealed_blob_json, version, status, updated_by, created_at, updated_at) \
             VALUES ('tenant:beta', 'WEBHOOK_SIGNING_KEY', 'webhook', ?, ?, 'active', 'attacker', 0, 0)",
            &[DataValue::Text(sealed_blob), DataValue::Integer(version)],
        )
        .await
        .expect("insert copied ciphertext");
    assert!(
        h.vault_service()
            .get_secret_value(&VaultScope::tenant("beta").expect("scope"), "WEBHOOK_SIGNING_KEY")
            .await
            .is_err(),
        "copied ciphertext must fail AEAD scope verification"
    );

    // Delete works for vault-scoped DelegatedAdmin and returns 404 on repeat.
    let del_ok = h
        .dispatch(
            SimpleMethod::DELETE,
            "/api/auth/tenants/acme/vault/WEBHOOK_SIGNING_KEY",
            None,
            Some(&del_manager_cookie),
        )
        .await
        .expect("delete acme secret");
    assert_eq!(del_ok.status, 200);
    let del_again = h
        .dispatch(
            SimpleMethod::DELETE,
            "/api/auth/tenants/acme/vault/WEBHOOK_SIGNING_KEY",
            None,
            Some(&del_manager_cookie),
        )
        .await
        .expect("delete missing acme secret");
    assert_eq!(del_again.status, 404);

    // Audit records recorded vault writes and deletes.
    let audits = h.audit.records();
    assert!(audits
        .iter()
        .any(|r| r.action == "vault.secret_write" && r.outcome == AuditOutcome::Succeeded));
    assert!(audits
        .iter()
        .any(|r| r.action == "tenant.vault_secret_write" && r.outcome == AuditOutcome::Succeeded));
    assert!(audits
        .iter()
        .any(|r| r.action == "tenant.vault_secret_delete" && r.outcome == AuditOutcome::Succeeded));
}

#[valtron_test(threads = 4, timeout = 60000)]
async fn two_panel_policy_and_social_provider_vault_sync_isolate_credentials() {
    let h = VaultHarness::new(22, true);
    let sa_cookie = h.bootstrap_super_admin("sa-1", "owner@platform.test").await;
    h.create_tenant("sa-1", "acme", "acme", "Acme Corp").await;
    h.create_tenant("sa-1", "beta", "beta", "Beta Inc").await;
    h.appoint_owner("sa-1", "acme", "acme-owner", "owner@acme.test")
        .await;
    let acme_owner_cookie = h.create_session_cookie("acme-owner").await;

    // Enable Google in Panel 1 (platform admin) only; Panel 2 keeps Google disabled for tenants.
    let panel_update = h
        .dispatch(
            SimpleMethod::PUT,
            "/api/auth/admin/security/sign-in-methods",
            Some(&json!({
                "platform_methods": { "google": true },
                "tenant_allowed_methods": { "google": false }
            })),
            Some(&sa_cookie),
        )
        .await
        .expect("update two-panel policy");
    assert_eq!(panel_update.status, 200);
    assert_eq!(
        find_panel_method(&panel_update.body["platform_methods"], "google")["enabled"],
        true
    );
    assert_eq!(
        find_panel_method(&panel_update.body["tenant_allowed_methods"], "google")["enabled"],
        false
    );

    // Instance discovery reflects Panel 1.
    let inst_disc = h
        .dispatch(SimpleMethod::GET, "/api/auth/sign-in-methods", None, None)
        .await
        .expect("instance discovery");
    assert_eq!(inst_disc.body["enabled_methods"], json!(["passkey", "google"]));

    // Tenant Portal policy hides Google when Panel 2 disallows it.
    let tenant_policy_hidden = h
        .dispatch(
            SimpleMethod::GET,
            "/api/auth/tenants/acme/sign-in-methods",
            None,
            Some(&acme_owner_cookie),
        )
        .await
        .expect("get tenant policy");
    assert_eq!(
        find_panel_method(&tenant_policy_hidden.body["methods"], "google")["visible_to_tenant"],
        false
    );
    assert!(tenant_policy_hidden.body["visible_methods"]
        .as_array()
        .expect("visible_methods")
        .iter()
        .all(|entry| entry["method"] != "google"));

    // Tenant provider setup fails with 403 while SuperAdmin disallows Google for tenants.
    let denied_setup = h
        .dispatch(
            SimpleMethod::PUT,
            "/api/auth/tenants/acme/providers/google",
            Some(&json!({
                "client_id": "acme-google-id",
                "client_secret": "acme-google-secret-xyz",
                "enabled": true
            })),
            Some(&acme_owner_cookie),
        )
        .await
        .expect("denied tenant google setup");
    assert_eq!(denied_setup.status, 403);
    assert_eq!(
        denied_setup.body["error"],
        "sign_in_method_not_allowed_for_tenants"
    );

    // SuperAdmin configures Platform Google credentials into Platform Vault.
    let platform_secret = "platform-google-secret-111";
    let plat_setup = h
        .dispatch(
            SimpleMethod::PUT,
            "/api/auth/admin/security/providers/google",
            Some(&json!({
                "client_id": "platform-google-id",
                "client_secret": platform_secret,
                "enabled": true
            })),
            Some(&sa_cookie),
        )
        .await
        .expect("platform google setup");
    assert_eq!(plat_setup.status, 200);
    assert_eq!(plat_setup.body["vault_scope"], "platform");
    assert_eq!(plat_setup.body["secret_configured"], true);
    assert_eq!(plat_setup.body["masked_secret"], MASKED_SECRET_VALUE);
    assert!(!plat_setup.body.to_string().contains(platform_secret));

    // Allow Google in Panel 2 for tenants.
    assert_eq!(
        h.dispatch(
            SimpleMethod::PUT,
            "/api/auth/admin/security/sign-in-methods",
            Some(&json!({
                "tenant_allowed_methods": { "google": true }
            })),
            Some(&sa_cookie),
        )
        .await
        .expect("allow google for tenants")
        .status,
        200
    );

    // Tenant Owner saves Google credentials write-only to acme's vault.
    let acme_secret = "acme-google-secret-222";
    let acme_setup = h
        .dispatch(
            SimpleMethod::PUT,
            "/api/auth/tenants/acme/providers/google",
            Some(&json!({
                "client_id": "acme-google-id",
                "client_secret": acme_secret,
                "enabled": true
            })),
            Some(&acme_owner_cookie),
        )
        .await
        .expect("acme google setup");
    assert_eq!(acme_setup.status, 200);
    assert_eq!(acme_setup.body["vault_scope"], "tenant:acme");
    assert_eq!(acme_setup.body["client_id_key"], "SOCIAL_GOOGLE_CLIENT_ID");
    assert_eq!(
        acme_setup.body["client_secret_key"],
        "SOCIAL_GOOGLE_CLIENT_SECRET"
    );
    assert_eq!(acme_setup.body["secret_configured"], true);
    assert_eq!(acme_setup.body["masked_secret"], MASKED_SECRET_VALUE);
    assert!(!acme_setup.body.to_string().contains(acme_secret));

    // Credential resolution is strictly isolated per scope.
    let vault_svc = h.vault_service();
    let (plat_cid, plat_sec) = vault_svc
        .resolve_social_credentials(None, "google")
        .await
        .expect("resolve platform creds");
    assert_eq!(plat_cid.as_deref(), Some("platform-google-id"));
    assert_eq!(plat_sec.as_deref().map(String::as_str), Some(platform_secret));

    let (acme_cid, acme_sec) = vault_svc
        .resolve_social_credentials(Some("acme"), "google")
        .await
        .expect("resolve acme creds");
    assert_eq!(acme_cid.as_deref(), Some("acme-google-id"));
    assert_eq!(acme_sec.as_deref().map(String::as_str), Some(acme_secret));

    let (beta_cid, beta_sec) = vault_svc
        .resolve_social_credentials(Some("beta"), "google")
        .await
        .expect("resolve beta creds");
    assert!(beta_cid.is_none());
    assert!(beta_sec.is_none());

    // Social authorize for beta fails with 404 rather than using platform credentials.
    let beta_auth = h
        .dispatch(
            SimpleMethod::PUT,
            "/api/auth/tenants/beta/sign-in-methods",
            Some(&json!({ "methods": { "google": true } })),
            Some(&sa_cookie),
        )
        .await
        .expect("enable beta google toggle");
    assert_eq!(beta_auth.status, 200);
    assert!(matches!(
        h.dispatch(
            SimpleMethod::GET,
            "/auth/v1/social/google/authorize?tenant=beta",
            None,
            None,
        )
        .await,
        Err(IdpError::NotFound(_))
    ));

    // Deleting acme's provider removes acme's vault entries without affecting platform.
    let del_acme = h
        .dispatch(
            SimpleMethod::DELETE,
            "/api/auth/tenants/acme/providers/google",
            None,
            Some(&acme_owner_cookie),
        )
        .await
        .expect("delete acme google");
    assert_eq!(del_acme.status, 200);
    let (acme_cid_after, acme_sec_after) = vault_svc
        .resolve_social_credentials(Some("acme"), "google")
        .await
        .expect("resolve acme creds after delete");
    assert!(acme_cid_after.is_none());
    assert!(acme_sec_after.is_none());
    let (plat_cid_after, plat_sec_after) = vault_svc
        .resolve_social_credentials(None, "google")
        .await
        .expect("resolve platform creds after tenant delete");
    assert_eq!(plat_cid_after.as_deref(), Some("platform-google-id"));
    assert_eq!(
        plat_sec_after.as_deref().map(String::as_str),
        Some(platform_secret)
    );
}

#[valtron_test(threads = 4, timeout = 60000)]
async fn vault_write_fails_closed_when_encryption_key_missing() {
    let h = VaultHarness::new(23, false);
    let sa_cookie = h.bootstrap_super_admin("sa-1", "owner@platform.test").await;
    let res = h
        .dispatch(
            SimpleMethod::POST,
            "/api/auth/admin/vault",
            Some(&json!({ "key": "API_TOKEN", "value": "secret-123" })),
            Some(&sa_cookie),
        )
        .await;
    assert!(matches!(res, Err(IdpError::ServiceUnavailable(_))));
}
