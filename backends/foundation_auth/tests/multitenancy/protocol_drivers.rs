//! Real SQLite + Cedar protocol drivers for multi-tenancy executable specifications.
//!
//! Every protocol driver constructs a fresh migrated SQLite database via
//! [`StorageProvider`], injects deterministic clock and entropy via [`Ctx`], and
//! drives the real production SQL + Cedar services.

use core::fmt::Write as _;
use std::sync::Arc;
use std::time::Duration;

use foundation_auth::accept_company_invitation::{
    AccessDecision, AccountState, IdentityProvider, InvitationError, InvitationId,
    InvitationService, InvitationState, MailboxProof, Password, ServiceId, SignInMethod,
    SqlInvitationService,
};
use foundation_auth::application_sign_in::{
    Account, AppSessionConfig, AppSignInError, AppSignInMethod, AppSignInService, Report,
    ReportOutcome, SignInOutcome, SqlAppSignInService,
};
use foundation_auth::company_access::{
    AccountId, Role, RoleError, SqlTenantRoleService, TenantId, TenantPolicy, TenantRoleService,
};
use foundation_auth::company_account_boundaries::{
    App, AppAccessService, BoundaryError, BoundaryOutcome, BoundarySignInMethod,
    SqlAppAccessService,
};
use foundation_auth::manage_company_members::{
    EmailAddress, Invitation, InvitationConfig, LinkedMethod, MemberError, MemberManagementService,
    SqlMemberManagementService,
};
use foundation_auth::ownership::{
    Ownership, OwnershipConfig, OwnershipEstablished, OwnershipService, SetupError, SetupStarted,
    SqlOwnershipService, Token, UserId,
};
use foundation_auth::server::services::user_service::hash_password;
use foundation_compact::time::unix_millis;
use foundation_context::Ctx;
use foundation_core::valtron::SimulatedClock;
use foundation_db::{DataValue, QueryStore, StorageBackend, StorageProvider};
use futures_lite::StreamExt;
use tempfile::TempDir;

use super::stubs::{EmailStub, IdentityProviderStub, UnavailableQueryStore};

/// Create a fresh migrated SQLite [`QueryStore`] with deterministic simulated clock and entropy.
pub async fn new_migrated_store(
    seed: u64,
) -> (Arc<dyn QueryStore>, Ctx, Arc<SimulatedClock>, TempDir) {
    let dir = tempfile::tempdir().expect("create tempdir");
    let db_path = dir.path().join("multitenancy.db");
    let clock = Arc::new(SimulatedClock::new(Duration::ZERO));
    clock.advance_wall(Duration::from_secs(1_700_000_000));
    let ctx = Ctx::fixed(Arc::clone(&clock) as Arc<dyn foundation_context::Clock>);
    ctx.store(foundation_testing::dst::simulated_env(&ctx, seed));

    let provider = StorageProvider::new(StorageBackend::Turso {
        url: db_path.to_str().expect("utf8 db path").to_string(),
        ctx: ctx.clone().into(),
    })
    .await
    .expect("initialize migrated sqlite store");

    (Arc::new(provider) as Arc<dyn QueryStore>, ctx, clock, dir)
}

/// Seed a main user row in `users` with optional password.
pub async fn seed_user(
    store: &dyn QueryStore,
    ctx: &Ctx,
    user_id: &str,
    email: &str,
    password: Option<&str>,
) {
    let now = unix_millis(ctx.clock().wall_now());
    let pw_hash = password.map(|pw| hash_password(pw, ctx).expect("hash password"));
    store
        .execute(
            "INSERT INTO users (id, email, username, password_hash, email_verified, email_verified_at, created_at, updated_at) \
             VALUES (?, ?, NULL, ?, 1, ?, ?, ?)",
            &[
                DataValue::Text(user_id.to_string()),
                DataValue::Text(email.trim().to_ascii_lowercase()),
                match pw_hash {
                    Some(h) => DataValue::Text(h),
                    None => DataValue::Null,
                },
                DataValue::Integer(now),
                DataValue::Integer(now),
                DataValue::Integer(now),
            ],
        )
        .await
        .expect("insert user");
}

/// Link a main user to a local tenant account in `tenant_user_links`.
pub async fn seed_tenant_user_link(
    store: &dyn QueryStore,
    ctx: &Ctx,
    main_user_id: &str,
    tenant_id: &TenantId,
    local_account_id: &AccountId,
) {
    let now = unix_millis(ctx.clock().wall_now());
    store
        .execute(
            "INSERT INTO tenant_user_links (main_user_id, tenant_id, local_account_id, created_at) \
             VALUES (?, ?, ?, ?)",
            &[
                DataValue::Text(main_user_id.to_string()),
                DataValue::Text(tenant_id.as_str().to_string()),
                DataValue::Text(local_account_id.as_str().to_string()),
                DataValue::Integer(now),
            ],
        )
        .await
        .expect("insert tenant_user_link");
}

/// Link a Google external identity directly in `user_provider_links`.
pub async fn seed_google_link(
    store: &dyn QueryStore,
    ctx: &Ctx,
    user_id: &str,
    subject: &str,
    email: &str,
) {
    let now = unix_millis(ctx.clock().wall_now());
    store
        .execute(
            "INSERT INTO upstream_providers (id, name, provider_type, client_id, is_active, created_at, updated_at) \
             VALUES ('google', 'Google', 'oidc', 'google-oidc', 1, ?, ?) \
             ON CONFLICT(id) DO NOTHING",
            &[DataValue::Integer(now), DataValue::Integer(now)],
        )
        .await
        .expect("seed google provider");
    let link_id = ctx.require_env().expect("env").ids().next_id().to_string();
    store
        .execute(
            "INSERT INTO user_provider_links (id, user_id, provider_id, upstream_subject, upstream_email, created_at, last_used_at) \
             VALUES (?, ?, 'google', ?, ?, ?, ?)",
            &[
                DataValue::Text(link_id),
                DataValue::Text(user_id.to_string()),
                DataValue::Text(subject.to_string()),
                DataValue::Text(email.trim().to_ascii_lowercase()),
                DataValue::Integer(now),
                DataValue::Integer(now),
            ],
        )
        .await
        .expect("seed google provider link");
}

// ============================================================================
// Story 00: Ownership Protocol Driver
// ============================================================================

/// Protocol driver backed by [`SqlOwnershipService`] and real SQLite.
pub struct SqlOwnershipProtocolDriver {
    pub store: Arc<dyn QueryStore>,
    pub email_stub: EmailStub,
    pub ctx: Ctx,
    pub startup_secret: String,
    pub owner_email: String,
    _tempdir: TempDir,
}

impl SqlOwnershipProtocolDriver {
    /// Construct a fresh protocol driver with a migrated database.
    pub async fn setup(seed: u64) -> Self {
        let (store, ctx, _clock, tempdir) = new_migrated_store(seed).await;
        let suffix = ctx.require_env().expect("env").ids().next_id().to_string();
        let startup_secret = format!("startup-secret-{suffix}");
        let owner_email = format!("owner-{suffix}@platform.test");
        Self {
            store,
            email_stub: EmailStub::new(),
            ctx,
            startup_secret,
            owner_email,
            _tempdir: tempdir,
        }
    }

    /// Build the production [`SqlOwnershipService`].
    #[must_use]
    pub fn service(&self) -> SqlOwnershipService<dyn QueryStore> {
        SqlOwnershipService::new(
            Arc::clone(&self.store),
            self.email_stub.sender(),
            self.ctx.clone(),
            self.startup_secret.clone(),
            self.owner_email.clone(),
            OwnershipConfig::default(),
        )
    }

    /// Build a production [`SqlOwnershipService`] pointing at an unavailable store.
    #[must_use]
    pub fn unavailable_service(&self) -> SqlOwnershipService<dyn QueryStore> {
        SqlOwnershipService::new(
            Arc::new(UnavailableQueryStore) as Arc<dyn QueryStore>,
            self.email_stub.sender(),
            self.ctx.clone(),
            self.startup_secret.clone(),
            self.owner_email.clone(),
            OwnershipConfig::default(),
        )
    }

    pub async fn start_setup(
        &self,
        actor: &UserId,
        secret: &str,
    ) -> Result<SetupStarted, SetupError> {
        self.service().start_setup(actor.clone(), secret).await
    }

    pub async fn establish_owner(
        &self,
        actor: &UserId,
        token: &Token,
    ) -> Result<OwnershipEstablished, SetupError> {
        self.service().establish_owner(actor.clone(), token).await
    }

    pub async fn read_ownership(&self) -> Ownership {
        self.service().read_ownership().await
    }

    /// Dump all rows of `super_admin` and `verification_tokens` to assert zero leaked secrets.
    pub async fn dump_ownership_tables_text(&self) -> String {
        let mut out = String::new();
        let mut schema_stream = self
            .store
            .query(
                "SELECT sql FROM sqlite_master WHERE name IN ('super_admin', 'verification_tokens')",
                &[],
            )
            .await
            .expect("query sqlite_master");
        while let Some(Ok(row)) = schema_stream.next().await {
            if let Ok(sql) = row.get_by_name::<String>("sql") {
                out.push_str(&sql);
                out.push('\n');
            }
        }
        drop(schema_stream);

        let mut sa_stream = self
            .store
            .query("SELECT main_user_id, email FROM super_admin", &[])
            .await
            .expect("query super_admin");
        while let Some(Ok(row)) = sa_stream.next().await {
            let uid: String = row.get_by_name("main_user_id").unwrap_or_default();
            let email: String = row.get_by_name("email").unwrap_or_default();
            let _ = writeln!(out, "{uid} {email}");
        }
        drop(sa_stream);

        let mut vt_stream = self
            .store
            .query(
                "SELECT identifier, token, type, metadata FROM verification_tokens",
                &[],
            )
            .await
            .expect("query verification_tokens");
        while let Some(Ok(row)) = vt_stream.next().await {
            let ident: String = row.get_by_name("identifier").unwrap_or_default();
            let tok: String = row.get_by_name("token").unwrap_or_default();
            let typ: String = row.get_by_name("type").unwrap_or_default();
            let meta: String = row.get_by_name("metadata").unwrap_or_default();
            let _ = writeln!(out, "{ident} {tok} {typ} {meta}");
        }
        out
    }
}

// ============================================================================
// Story 02: Company Access, Member Management, and Invitation Protocol Driver
// ============================================================================

/// Protocol driver for all Story 02 features backed by real SQLite, Cedar, and email stub.
pub struct SqlCompanyAccessProtocolDriver {
    pub store: Arc<dyn QueryStore>,
    pub email_stub: EmailStub,
    pub identity_stub: Arc<IdentityProviderStub>,
    pub ctx: Ctx,
    pub super_admin: AccountId,
    pub acme: TenantId,
    pub beta: TenantId,
    _tempdir: TempDir,
}

impl SqlCompanyAccessProtocolDriver {
    /// Provision a ready instance with a `SuperAdmin` and both Acme and Beta tenants.
    pub async fn setup(seed: u64) -> Self {
        let (store, ctx, _clock, tempdir) = new_migrated_store(seed).await;
        let email_stub = EmailStub::new();
        let identity_stub = Arc::new(IdentityProviderStub::new());

        let suffix = ctx.require_env().expect("env").ids().next_id().to_string();
        let super_admin_uid = UserId::new(&format!("super-admin-{suffix}"));
        let owner_email = format!("super-{suffix}@platform.test");
        seed_user(
            store.as_ref(),
            &ctx,
            super_admin_uid.as_str(),
            &owner_email,
            None,
        )
        .await;

        let ownership_svc = SqlOwnershipService::new(
            Arc::clone(&store),
            email_stub.sender(),
            ctx.clone(),
            "init-secret",
            &owner_email,
            OwnershipConfig::default(),
        );
        let started = ownership_svc
            .start_setup(super_admin_uid.clone(), "init-secret")
            .await
            .expect("start setup");
        ownership_svc
            .establish_owner(super_admin_uid.clone(), &started.token)
            .await
            .expect("establish super admin");

        let super_admin = AccountId::new(super_admin_uid.as_str());
        let acme = TenantId::new(&format!("acme-{suffix}"));
        let beta = TenantId::new(&format!("beta-{suffix}"));

        let role_svc = SqlTenantRoleService::new(Arc::clone(&store), ctx.clone());
        role_svc
            .create_tenant(
                &super_admin,
                acme.clone(),
                &format!("acme-{suffix}"),
                "Acme",
            )
            .await
            .expect("create acme");
        role_svc
            .create_tenant(
                &super_admin,
                beta.clone(),
                &format!("beta-{suffix}"),
                "Beta",
            )
            .await
            .expect("create beta");

        // Clear setup mail so tests observe only invitation emails.
        Self {
            store,
            email_stub: EmailStub::new(),
            identity_stub,
            ctx,
            super_admin,
            acme,
            beta,
            _tempdir: tempdir,
        }
    }

    #[must_use]
    pub fn role_service(&self) -> SqlTenantRoleService<dyn QueryStore> {
        SqlTenantRoleService::new(Arc::clone(&self.store), self.ctx.clone())
    }

    #[must_use]
    pub fn member_service(&self) -> SqlMemberManagementService<dyn QueryStore> {
        SqlMemberManagementService::new(
            Arc::clone(&self.store),
            self.email_stub.sender(),
            self.ctx.clone(),
            InvitationConfig::default(),
        )
    }

    #[must_use]
    pub fn invitation_service(&self) -> SqlInvitationService<dyn QueryStore> {
        SqlInvitationService::new(
            Arc::clone(&self.store),
            Arc::clone(&self.identity_stub) as Arc<dyn IdentityProvider>,
            self.ctx.clone(),
        )
    }

    /// Seed a user and grant them a role in a tenant as `SuperAdmin`.
    pub async fn seed_member(
        &self,
        tenant: &TenantId,
        label: &str,
        role: Role,
        password: Option<&str>,
    ) -> AccountId {
        let uid = self
            .ctx
            .require_env()
            .expect("env")
            .ids()
            .next_id()
            .to_string();
        let email = format!("{label}-{uid}@{}.test", tenant.as_str());
        seed_user(self.store.as_ref(), &self.ctx, &uid, &email, password).await;
        let account = AccountId::new(&uid);
        seed_tenant_user_link(self.store.as_ref(), &self.ctx, &uid, tenant, &account).await;
        self.role_service()
            .grant_role(&self.super_admin, tenant, &account, role)
            .await
            .expect("seed tenant member role");
        account
    }

    pub async fn appoint_owner(
        &self,
        actor: &AccountId,
        tenant: &TenantId,
        account: &AccountId,
    ) -> Result<(), RoleError> {
        self.role_service()
            .appoint_tenant_owner(actor, tenant, account)
            .await
    }

    pub async fn transfer_owner(
        &self,
        actor: &AccountId,
        tenant: &TenantId,
        from: &AccountId,
        to: &AccountId,
    ) -> Result<(), RoleError> {
        self.role_service()
            .transfer_tenant_owner(actor, tenant, from, to)
            .await
    }

    pub async fn grant_role(
        &self,
        actor: &AccountId,
        tenant: &TenantId,
        account: &AccountId,
        role: Role,
    ) -> Result<(), RoleError> {
        self.role_service()
            .grant_role(actor, tenant, account, role)
            .await
    }

    pub async fn remove_role(
        &self,
        actor: &AccountId,
        tenant: &TenantId,
        account: &AccountId,
        role: Role,
    ) -> Result<(), RoleError> {
        self.role_service()
            .remove_role(actor, tenant, account, role)
            .await
    }

    pub async fn tenant_owner(&self, tenant: &TenantId) -> Option<AccountId> {
        self.role_service()
            .tenant_owner(tenant)
            .await
            .expect("read tenant owner")
    }

    pub async fn has_role(&self, tenant: &TenantId, account: &AccountId, role: Role) -> bool {
        self.role_service()
            .has_role(tenant, account, role)
            .await
            .expect("check role")
    }

    pub async fn policies_of(&self, tenant: &TenantId, account: &AccountId) -> Vec<TenantPolicy> {
        self.role_service()
            .policies_of(tenant, account)
            .await
            .expect("evaluate cedar policies")
    }

    pub async fn invite_member(
        &self,
        tenant: &TenantId,
        actor: &AccountId,
        recipient: EmailAddress,
        role: Option<Role>,
    ) -> Result<Invitation, MemberError> {
        self.member_service()
            .invite_member(tenant, actor, recipient, role)
            .await
    }

    pub async fn view_linked_methods(
        &self,
        tenant: &TenantId,
        actor: &AccountId,
        member: &AccountId,
    ) -> Result<Vec<LinkedMethod>, MemberError> {
        self.member_service()
            .view_linked_methods(tenant, actor, member)
            .await
    }

    pub async fn accept_invitation(
        &self,
        invitation: &InvitationId,
        proof: Option<&MailboxProof>,
    ) -> Result<AccountId, InvitationError> {
        self.invitation_service()
            .request_acceptance(invitation, proof)
            .await
    }

    pub async fn complete_setup(
        &self,
        tenant: &TenantId,
        account: &AccountId,
        method: SignInMethod,
    ) -> Result<(), InvitationError> {
        self.invitation_service()
            .complete_sign_in_setup(tenant, account, method)
            .await
    }

    pub async fn invitation_state(&self, invitation: &InvitationId) -> InvitationState {
        self.invitation_service()
            .invitation_state(invitation)
            .await
            .expect("read invitation state")
    }

    pub async fn account_state(&self, tenant: &TenantId, account: &AccountId) -> AccountState {
        self.invitation_service()
            .account_state(tenant, account)
            .await
            .expect("read account state")
    }

    pub async fn request_access(
        &self,
        tenant: &TenantId,
        account: &AccountId,
        service: &ServiceId,
    ) -> AccessDecision {
        self.invitation_service()
            .request_access(tenant, account, service)
            .await
            .expect("request access")
    }

    pub async fn request_central_admin_access(&self, actor: &UserId) -> AccessDecision {
        self.invitation_service()
            .request_central_admin_access(actor)
            .await
            .expect("request central admin access")
    }

    pub async fn suspend_tenant(
        &self,
        actor: &AccountId,
        tenant: &TenantId,
    ) -> Result<(), InvitationError> {
        self.invitation_service()
            .suspend_tenant(actor, tenant)
            .await
    }

    /// Helper to invite, accept, and activate an account with a chosen method.
    pub async fn onboard_member(
        &self,
        tenant: &TenantId,
        inviter: &AccountId,
        email: &str,
        role: Option<Role>,
        method: SignInMethod,
    ) -> AccountId {
        let invitation = self
            .invite_member(tenant, inviter, EmailAddress::new(email), role)
            .await
            .expect("invite member");
        let proof = MailboxProof::new(
            &self
                .email_stub
                .last_invitation_proof()
                .expect("invitation mail proof"),
        );
        let account = self
            .accept_invitation(&invitation.id, Some(&proof))
            .await
            .expect("accept invitation");
        self.complete_setup(tenant, &account, method)
            .await
            .expect("complete sign-in setup");
        account
    }

    /// Convenience constructor for a password method.
    #[must_use]
    pub fn password_method(secret: &str) -> SignInMethod {
        SignInMethod::Password(Password::new(secret))
    }
}

// ============================================================================
// Story 03: Tenant Application Sign-In & Account Boundaries Protocol Driver
// ============================================================================

/// Protocol driver for Story 03 backed by real SQLite, Cedar, simulated clock, and identity stub.
pub struct SqlAppSignInProtocolDriver {
    pub store: Arc<dyn QueryStore>,
    pub identity_stub: Arc<IdentityProviderStub>,
    pub ctx: Ctx,
    pub clock: Arc<SimulatedClock>,
    pub acme: TenantId,
    pub beta: TenantId,
    pub alex_user: UserId,
    pub alex_acme_account: Account,
    pub alex_email: String,
    pub alex_password: String,
    pub alex_google_sub: String,
    _tempdir: TempDir,
}

impl SqlAppSignInProtocolDriver {
    /// Provision Acme and Beta tenants and an active Acme account for Alex.
    #[allow(clippy::too_many_lines)]
    pub async fn setup(seed: u64) -> Self {
        let (store, ctx, clock, tempdir) = new_migrated_store(seed).await;
        let email_stub = EmailStub::new();
        let identity_stub = Arc::new(IdentityProviderStub::new());

        let suffix = ctx.require_env().expect("env").ids().next_id().to_string();
        let super_admin_uid = UserId::new(&format!("super-{suffix}"));
        let owner_email = format!("owner-{suffix}@platform.test");
        seed_user(
            store.as_ref(),
            &ctx,
            super_admin_uid.as_str(),
            &owner_email,
            None,
        )
        .await;

        let ownership_svc = SqlOwnershipService::new(
            Arc::clone(&store),
            email_stub.sender(),
            ctx.clone(),
            "setup-secret",
            &owner_email,
            OwnershipConfig::default(),
        );
        let started = ownership_svc
            .start_setup(super_admin_uid.clone(), "setup-secret")
            .await
            .expect("start setup");
        ownership_svc
            .establish_owner(super_admin_uid.clone(), &started.token)
            .await
            .expect("establish owner");

        let super_admin = AccountId::new(super_admin_uid.as_str());
        let acme = TenantId::new(&format!("acme-{suffix}"));
        let beta = TenantId::new(&format!("beta-{suffix}"));

        let role_svc = SqlTenantRoleService::new(Arc::clone(&store), ctx.clone());
        role_svc
            .create_tenant(
                &super_admin,
                acme.clone(),
                &format!("acme-{suffix}"),
                "Acme",
            )
            .await
            .expect("create acme");
        role_svc
            .create_tenant(
                &super_admin,
                beta.clone(),
                &format!("beta-{suffix}"),
                "Beta",
            )
            .await
            .expect("create beta");

        let alex_user = UserId::new(&format!("alex-user-{suffix}"));
        let alex_account_id = AccountId::new(&format!("alex-acme-{suffix}"));
        let alex_email = format!("alex-{suffix}@acme.test");
        let alex_password = "AlexStrongPassword123!".to_string();
        let alex_google_sub = format!("google-sub-alex-{suffix}");

        seed_user(
            store.as_ref(),
            &ctx,
            alex_user.as_str(),
            &alex_email,
            Some(&alex_password),
        )
        .await;
        seed_tenant_user_link(
            store.as_ref(),
            &ctx,
            alex_user.as_str(),
            &acme,
            &alex_account_id,
        )
        .await;
        seed_google_link(
            store.as_ref(),
            &ctx,
            alex_user.as_str(),
            &alex_google_sub,
            &alex_email,
        )
        .await;
        role_svc
            .grant_role(&super_admin, &acme, &alex_account_id, Role::OrdinaryMember)
            .await
            .expect("grant alex acme membership");

        Self {
            store,
            identity_stub,
            ctx,
            clock,
            acme: acme.clone(),
            beta,
            alex_user,
            alex_acme_account: Account {
                tenant: acme,
                id: alex_account_id,
            },
            alex_email,
            alex_password,
            alex_google_sub,
            _tempdir: tempdir,
        }
    }

    #[must_use]
    pub fn app_sign_in_service(&self) -> SqlAppSignInService<dyn QueryStore> {
        SqlAppSignInService::new(
            Arc::clone(&self.store),
            Arc::clone(&self.identity_stub) as Arc<dyn IdentityProvider>,
            self.ctx.clone(),
            AppSessionConfig::default().with_session_ttl_seconds(3600),
        )
    }

    #[must_use]
    pub fn boundary_service(&self) -> SqlAppAccessService<dyn QueryStore> {
        SqlAppAccessService::new(
            Arc::clone(&self.store),
            Arc::clone(&self.identity_stub) as Arc<dyn IdentityProvider>,
            self.ctx.clone(),
            AppSessionConfig::default().with_session_ttl_seconds(3600),
        )
    }

    /// Advance the simulated clock past the session TTL to expire active sessions.
    pub fn advance_past_session_expiry(&self) {
        self.clock.advance_wall(Duration::from_secs(7200));
    }

    pub async fn sign_in(
        &self,
        tenant: &TenantId,
        user: &UserId,
        method: AppSignInMethod,
    ) -> Result<SignInOutcome, AppSignInError> {
        self.app_sign_in_service()
            .sign_in(tenant, user, method)
            .await
    }

    pub async fn read_report(
        &self,
        tenant: &TenantId,
        user: &UserId,
        report: Report,
    ) -> Result<ReportOutcome, AppSignInError> {
        self.app_sign_in_service()
            .read_report(tenant, user, report)
            .await
    }

    pub async fn can_read_report(&self, account: &Account, report: Report) -> bool {
        self.app_sign_in_service()
            .can_read_report(account, report)
            .await
            .expect("check report policy")
    }

    pub async fn grant_report_access(&self, account: &Account, report: Report) {
        self.app_sign_in_service()
            .grant_report_access(account, report)
            .await
            .expect("grant report access");
    }

    pub async fn boundary_sign_in(
        &self,
        tenant: &TenantId,
        user: &UserId,
        method: BoundarySignInMethod,
    ) -> Result<BoundaryOutcome, BoundaryError> {
        self.boundary_service().sign_in(tenant, user, method).await
    }

    pub async fn enter_app(
        &self,
        session_tenant: &TenantId,
        account: &AccountId,
        app: App,
    ) -> Result<AccessDecision, BoundaryError> {
        self.boundary_service()
            .enter_app(session_tenant, account, app)
            .await
    }

    /// Count rows in `user_provider_links` for Alex to prove no link was added.
    pub async fn count_provider_links(&self, user: &UserId) -> i64 {
        let mut stream = self
            .store
            .query(
                "SELECT COUNT(*) AS cnt FROM user_provider_links WHERE user_id = ?",
                &[DataValue::Text(user.as_str().to_string())],
            )
            .await
            .expect("count provider links");
        let row = stream.next().await.expect("row").expect("ok");
        row.get_by_name("cnt").expect("cnt")
    }
}
