use std::sync::Arc;
#[cfg(not(target_family = "wasm"))]
use std::time::Duration;

#[cfg(not(target_family = "wasm"))]
use foundation_core::valtron::{execute, from_future, sleep_async};
#[cfg(not(target_family = "wasm"))]
use foundation_http::native::serve::Serve;
#[cfg(not(target_family = "wasm"))]
use foundation_http::shared::app::HttpApp;
use foundation_http::shared::context::Ctx;
#[cfg(not(target_family = "wasm"))]
use foundation_http::{ShutdownSignal, SimpleMethod};

use super::config::IdpConfig;
#[cfg(not(target_family = "wasm"))]
use super::handlers::serve_adapter::{RoutePrefix, SocialLoginEnabled};
#[cfg(not(target_family = "wasm"))]
use super::handlers::ServeAdapter;
use super::handlers::{IdpError, IdpHandlerCore};
use super::services::{AuditSink, ProviderService, SecurityEventPublisher};
use super::storage::{HandlerStorage, StorageOpError};
use crate::shared::auth_session::memory::MemoryAuthSessionStore;
use foundation_db::{KeyValueStore, MemoryStorage, QueryStore};
use foundation_email::EmailSender;

/// The path prefix the OIDC routes use when none is given.
pub const DEFAULT_ROUTE_PREFIX: &str = "/idp";

/// The `IdP` server: routes plus the config and storage its handlers share.
///
/// `KV` is the cache for short-lived handshake state (`PoW`, WebAuthn); the
/// default is the in-memory store.
pub struct IdpServer<KV: KeyValueStore + Clone + 'static = MemoryStorage> {
    config: IdpConfig,
    storage: Arc<HandlerStorage<KV>>,
    social_enabled: bool,
    audit_sink: Option<Arc<dyn AuditSink>>,
    security_event_publisher: Option<Arc<dyn SecurityEventPublisher>>,
    ctx: Ctx,
    /// The path prefix the OIDC routes are registered under. Default
    /// [`DEFAULT_ROUTE_PREFIX`] (`"/idp"`).
    route_prefix: String,
    /// Decrypts upstream client secrets at the token exchange. When absent, a
    /// provider that has a secret cannot complete social login, and the
    /// handler answers with an error instead of a public-client exchange.
    provider_service: Option<Arc<ProviderService<dyn QueryStore>>>,
    /// Optional transactional email sender for magic links, email one-time
    /// passwords (OTPs), and password reset delivery.
    email_sender: Option<Arc<dyn EmailSender>>,
}

impl<KV: KeyValueStore + Clone + 'static> IdpServer<KV> {
    /// Build the server over a config and storage.
    ///
    /// # Panics
    ///
    /// Panics if the cache cannot make single-use data single use, or the
    /// session key is too short (see [`try_new`](Self::try_new)); use
    /// `try_new` to handle those errors.
    #[must_use]
    pub fn new(config: IdpConfig, storage: Arc<HandlerStorage<KV>>, ctx: Ctx) -> Self {
        Self::try_new(config, storage, ctx).unwrap_or_else(|e| panic!("{e}"))
    }

    /// Build the server over a config and storage, or refuse.
    ///
    /// `ToS` codes and MFA challenges live in the cache and must work once. That
    /// needs an atomic `KeyValueStore::take`. A cache without it (Workers KV)
    /// is refused unless `IdpConfig::allow_non_atomic_cache` is set. Use D1
    /// or a Durable Object for the cache instead.
    ///
    /// # Errors
    ///
    /// Returns [`IdpError::Internal`] if the cache `take` is not atomic and the
    /// risk is not accepted, or if `IdpConfig::session_key` is shorter than 32
    /// bytes.
    pub fn try_new(
        config: IdpConfig,
        storage: Arc<HandlerStorage<KV>>,
        ctx: Ctx,
    ) -> Result<Self, IdpError> {
        if !storage.cache.take_is_atomic() && !config.allow_non_atomic_cache {
            return Err(IdpError::Internal(
                "the cache has no atomic take, so one-time codes (ToS codes, MFA challenges) \
                 could be used twice by two simultaneous requests. Use a cache with an atomic \
                 take (memory, SQL, D1) or set IdpConfig::allow_non_atomic_cache to accept the risk"
                    .into(),
            ));
        }
        if config.session_key.len() < 32 {
            return Err(IdpError::Internal(
                "IdpConfig::session_key must be at least 32 bytes".into(),
            ));
        }
        Ok(Self {
            config,
            storage,
            social_enabled: false,
            audit_sink: None,
            security_event_publisher: None,
            ctx,
            route_prefix: DEFAULT_ROUTE_PREFIX.to_string(),
            provider_service: None,
            email_sender: None,
        })
    }

    /// Give the server the provider service that decrypts upstream client
    /// secrets at the token exchange. Social login with a provider that has a
    /// secret needs it; social login with a public client works without it.
    #[must_use]
    pub fn with_provider_service(mut self, service: Arc<ProviderService<dyn QueryStore>>) -> Self {
        self.provider_service = Some(service);
        self
    }

    /// Set the transactional email sender used for magic links, email one-time
    /// passwords (OTPs), and password reset emails.
    #[must_use]
    pub fn with_email_sender(mut self, sender: Arc<dyn EmailSender>) -> Self {
        self.email_sender = Some(sender);
        self
    }

    /// Set the path prefix the OIDC routes are registered under. The default is
    /// [`DEFAULT_ROUTE_PREFIX`] (`"/idp"`). The handlers build the upstream
    /// callback URL from this prefix, so it must match the prefix that
    /// [`register_routes`](Self::register_routes) uses.
    #[must_use]
    pub fn with_route_prefix(mut self, prefix: impl Into<String>) -> Self {
        self.route_prefix = prefix.into();
        self
    }

    /// Delete expired short-lived state (`ToS` codes, MFA challenges, `PoW`
    /// challenges) from the cache; returns how many entries it deleted. Call
    /// it on a timer. See [`HandlerStorage::sweep_expired`].
    ///
    /// # Errors
    ///
    /// Returns [`StorageOpError`] if a cache call fails.
    pub async fn sweep_expired(&self) -> Result<usize, StorageOpError> {
        self.storage.sweep_expired().await
    }

    /// Start the cache sweeper: a valtron task that calls
    /// [`sweep_expired`](Self::sweep_expired) every `IdpConfig::sweep_interval`
    /// (default 5 minutes) and ends when `shutdown` is set. Pass the signal you
    /// give to the HTTP server. Needs an initialised valtron pool.
    ///
    /// The task sleeps with the valtron timer (no thread, no worker is held
    /// while it waits) and checks `shutdown` at least every 500 ms.
    ///
    /// # Errors
    ///
    /// Returns [`IdpError::Internal`] if the valtron pool is not initialised.
    #[cfg(not(target_family = "wasm"))]
    pub fn start_sweeper(&self, shutdown: Arc<ShutdownSignal>) -> Result<(), IdpError> {
        let storage = Arc::clone(&self.storage);
        let interval = self.config.sweep_interval;
        let slice = interval.min(Duration::from_millis(500));
        let ctx = self.ctx.clone();
        let task = from_future(async move {
            while !shutdown.probe() {
                if let Err(e) = storage.sweep_expired().await {
                    tracing::error!(error = %e, "IdP cache sweep failed");
                }
                let mut waited = Duration::ZERO;
                while waited < interval && !shutdown.probe() {
                    sleep_async(slice, &ctx).await;
                    waited += slice;
                }
            }
        });
        // The task runs on the pool; the handle is not needed.
        execute(task, None).map_err(|e| IdpError::Internal(format!("valtron: {e}")))?;
        Ok(())
    }

    /// Turn on social login: the routes `GET {prefix}/authorize?provider=...`
    /// and `GET {prefix}/callback` store their pending state in the shared
    /// [`PendingSignInStore`](super::services::PendingSignInStore).
    #[must_use]
    pub fn with_social_login(mut self, _store: Arc<MemoryAuthSessionStore>) -> Self {
        self.social_enabled = true;
        self
    }

    /// Enable or disable KV-backed social login routes.
    #[must_use]
    pub fn with_social_login_enabled(mut self, enabled: bool) -> Self {
        self.social_enabled = enabled;
        self
    }

    /// Set the audit sink used by the fail-closed audit door.
    #[must_use]
    pub fn with_audit_sink(mut self, sink: Arc<dyn AuditSink>) -> Self {
        self.audit_sink = Some(sink);
        self
    }

    /// Set the publisher used for RFC 8417 Security Event Tokens.
    #[must_use]
    pub fn with_security_event_publisher(
        mut self,
        publisher: Arc<dyn SecurityEventPublisher>,
    ) -> Self {
        self.security_event_publisher = Some(publisher);
        self
    }

    /// Convert this server configuration into a platform-agnostic
    /// [`IdpHandlerCore`] that handles requests on native and WebAssembly
    /// (Wasm) hosts.
    #[must_use]
    pub fn into_handler_core(self) -> IdpHandlerCore<KV> {
        let mut core = IdpHandlerCore::new(Arc::new(self.config), self.storage, self.ctx)
            .with_route_prefix(self.route_prefix)
            .with_social_login_enabled(self.social_enabled);
        if let Some(sink) = self.audit_sink {
            core = core.with_audit_sink(sink);
        }
        if let Some(publisher) = self.security_event_publisher {
            core = core.with_security_event_publisher(publisher);
        }
        if let Some(service) = self.provider_service {
            core = core.with_provider_service(service);
        }
        if let Some(sender) = self.email_sender {
            core = core.with_email_sender(sender);
        }
        core
    }

    // One flat route table keeps every registered path visible together.
    #[allow(clippy::too_many_lines)]
    #[cfg(not(target_family = "wasm"))]
    pub fn register_routes(app: &mut HttpApp<Arc<dyn Serve>>, prefix: &str) {
        let p = prefix.trim_end_matches('/');
        app.route::<ServeAdapter<KV>>(
            SimpleMethod::GET,
            &format!("{p}/.well-known/openid-configuration"),
        );
        app.route::<ServeAdapter<KV>>(SimpleMethod::GET, &format!("{p}/.well-known/jwks.json"));
        app.route::<ServeAdapter<KV>>(SimpleMethod::GET, &format!("{p}/authorize"));
        app.route::<ServeAdapter<KV>>(SimpleMethod::POST, &format!("{p}/token"));
        app.route::<ServeAdapter<KV>>(SimpleMethod::GET, &format!("{p}/userinfo"));
        app.route::<ServeAdapter<KV>>(SimpleMethod::POST, &format!("{p}/introspect"));
        app.route::<ServeAdapter<KV>>(SimpleMethod::POST, &format!("{p}/device/authorize"));
        // F011 — social login callback (authorize is already registered above)
        app.route::<ServeAdapter<KV>>(SimpleMethod::GET, &format!("{p}/callback"));
        // F02 — auth endpoints (unified login, MFA, logout)
        app.route::<ServeAdapter<KV>>(SimpleMethod::POST, "/auth/v1/oidc/authorize");
        app.route::<ServeAdapter<KV>>(SimpleMethod::POST, "/auth/v1/mfa");
        app.route::<ServeAdapter<KV>>(SimpleMethod::POST, "/auth/v1/mfa/totp/enroll/start");
        app.route::<ServeAdapter<KV>>(SimpleMethod::POST, "/auth/v1/mfa/totp/enroll/confirm");
        app.route::<ServeAdapter<KV>>(SimpleMethod::POST, "/auth/v1/oidc/logout");
        // F03 — registration endpoints
        app.route::<ServeAdapter<KV>>(SimpleMethod::POST, "/auth/v1/users/register");
        // F04 — password reset endpoints
        app.route::<ServeAdapter<KV>>(SimpleMethod::POST, "/auth/v1/users/request_reset");
        app.route::<ServeAdapter<KV>>(SimpleMethod::PUT, "/auth/v1/users/:id/reset");
        // F05 — Proof of Work endpoints
        app.route::<ServeAdapter<KV>>(SimpleMethod::GET, "/auth/v1/pow");
        app.route::<ServeAdapter<KV>>(SimpleMethod::POST, "/auth/v1/pow");
        // F08 — template/config API endpoints
        app.route::<ServeAdapter<KV>>(SimpleMethod::GET, "/auth/v1/templates/config");
        app.route::<ServeAdapter<KV>>(SimpleMethod::GET, "/auth/v1/templates/password_policy");
        // F09 — account management endpoints
        app.route::<ServeAdapter<KV>>(SimpleMethod::GET, "/auth/v1/users/:id");
        app.route::<ServeAdapter<KV>>(SimpleMethod::PUT, "/auth/v1/users/:id");
        app.route::<ServeAdapter<KV>>(SimpleMethod::POST, "/auth/v1/users/:id/change_password");
        app.route::<ServeAdapter<KV>>(SimpleMethod::GET, "/auth/v1/users/:id/sessions");
        app.route::<ServeAdapter<KV>>(SimpleMethod::POST, "/auth/v1/users/:id/revoke");
        // F06 — WebAuthn/FIDO2 endpoints
        app.route::<ServeAdapter<KV>>(SimpleMethod::POST, "/auth/v1/webauthn/register/start");
        app.route::<ServeAdapter<KV>>(SimpleMethod::POST, "/auth/v1/webauthn/register/finish");
        app.route::<ServeAdapter<KV>>(SimpleMethod::POST, "/auth/v1/webauthn/login/start");
        app.route::<ServeAdapter<KV>>(SimpleMethod::POST, "/auth/v1/webauthn/login/finish");
        app.route::<ServeAdapter<KV>>(SimpleMethod::DELETE, "/auth/v1/webauthn/:id");
        app.route::<ServeAdapter<KV>>(SimpleMethod::PUT, "/auth/v1/webauthn/:id");
        // F06 — passkey-only login endpoints
        app.route::<ServeAdapter<KV>>(SimpleMethod::POST, "/auth/v1/passkey/login/start");
        app.route::<ServeAdapter<KV>>(SimpleMethod::POST, "/auth/v1/passkey/login/finish");
        // F07 — Terms of Service endpoints
        app.route::<ServeAdapter<KV>>(SimpleMethod::GET, "/auth/v1/tos/latest");
        app.route::<ServeAdapter<KV>>(SimpleMethod::POST, "/auth/v1/tos/accept");
        // Passwordless email login endpoints
        app.route::<ServeAdapter<KV>>(SimpleMethod::POST, "/auth/v1/magic-link/request");
        app.route::<ServeAdapter<KV>>(SimpleMethod::GET, "/auth/v1/magic-link/verify");
        app.route::<ServeAdapter<KV>>(SimpleMethod::POST, "/auth/v1/magic-link/verify");
        app.route::<ServeAdapter<KV>>(SimpleMethod::POST, "/auth/v1/email-otp/request");
        app.route::<ServeAdapter<KV>>(SimpleMethod::POST, "/auth/v1/email-otp/verify");
        // Public social login discovery and direct browser OAuth/OIDC endpoints
        app.route::<ServeAdapter<KV>>(SimpleMethod::GET, "/auth/v1/social/providers");
        app.route::<ServeAdapter<KV>>(SimpleMethod::GET, "/auth/v1/social/:id/authorize");
        app.route::<ServeAdapter<KV>>(SimpleMethod::GET, "/auth/v1/social/:id/callback");
        // Upstream provider administration endpoints
        app.route::<ServeAdapter<KV>>(SimpleMethod::GET, "/auth/v1/admin/providers");
        app.route::<ServeAdapter<KV>>(SimpleMethod::POST, "/auth/v1/admin/providers");
        app.route::<ServeAdapter<KV>>(SimpleMethod::GET, "/auth/v1/admin/providers/:id");
        app.route::<ServeAdapter<KV>>(SimpleMethod::PUT, "/auth/v1/admin/providers/:id");
        app.route::<ServeAdapter<KV>>(SimpleMethod::DELETE, "/auth/v1/admin/providers/:id");
        app.route::<ServeAdapter<KV>>(SimpleMethod::PUT, "/auth/v1/admin/providers/:id/secret");
        // Platform ownership and multi-tenant management endpoints
        app.route::<ServeAdapter<KV>>(SimpleMethod::GET, "/auth/v1/platform/ownership");
        app.route::<ServeAdapter<KV>>(SimpleMethod::POST, "/auth/v1/platform/ownership/start");
        app.route::<ServeAdapter<KV>>(SimpleMethod::POST, "/auth/v1/platform/ownership/claim");
        app.route::<ServeAdapter<KV>>(SimpleMethod::GET, "/auth/v1/tenants");
        app.route::<ServeAdapter<KV>>(SimpleMethod::POST, "/auth/v1/tenants");
        app.route::<ServeAdapter<KV>>(SimpleMethod::PUT, "/auth/v1/tenants/:id");
        app.route::<ServeAdapter<KV>>(SimpleMethod::DELETE, "/auth/v1/tenants/:id");
        app.route::<ServeAdapter<KV>>(SimpleMethod::POST, "/auth/v1/tenants/:id/suspend");
        app.route::<ServeAdapter<KV>>(SimpleMethod::POST, "/auth/v1/tenants/:id/reactivate");
        app.route::<ServeAdapter<KV>>(SimpleMethod::POST, "/auth/v1/tenants/:id/owner");
        app.route::<ServeAdapter<KV>>(SimpleMethod::POST, "/auth/v1/tenants/:id/roles");
        app.route::<ServeAdapter<KV>>(SimpleMethod::POST, "/auth/v1/tenants/:id/invitations");
        app.route::<ServeAdapter<KV>>(
            SimpleMethod::POST,
            "/auth/v1/tenants/:id/invitations/accept",
        );
        app.route::<ServeAdapter<KV>>(
            SimpleMethod::POST,
            "/auth/v1/tenants/:id/invitations/activate",
        );
        app.route::<ServeAdapter<KV>>(SimpleMethod::GET, "/auth/v1/tenants/:id/members");
        app.route::<ServeAdapter<KV>>(SimpleMethod::POST, "/auth/v1/tenants/:id/authorize");
        app.route::<ServeAdapter<KV>>(SimpleMethod::GET, "/auth/v1/tenants/:id/apps");
        app.route::<ServeAdapter<KV>>(SimpleMethod::POST, "/auth/v1/tenants/:id/apps");
        app.route::<ServeAdapter<KV>>(SimpleMethod::GET, "/auth/v1/tenants/:id/apps/:app_id");
        app.route::<ServeAdapter<KV>>(SimpleMethod::PUT, "/auth/v1/tenants/:id/apps/:app_id");
        app.route::<ServeAdapter<KV>>(SimpleMethod::DELETE, "/auth/v1/tenants/:id/apps/:app_id");
        app.route::<ServeAdapter<KV>>(SimpleMethod::GET, "/auth/v1/tenants/:id/local-rules");
        app.route::<ServeAdapter<KV>>(SimpleMethod::PUT, "/auth/v1/tenants/:id/local-rules");
        // Delegated multi-tenant administration endpoints
        app.route::<ServeAdapter<KV>>(SimpleMethod::GET, "/auth/v1/admin/delegated-admins");
        app.route::<ServeAdapter<KV>>(SimpleMethod::POST, "/auth/v1/admin/delegated-admins");
        app.route::<ServeAdapter<KV>>(SimpleMethod::GET, "/auth/v1/admin/delegated-admins/:id");
        app.route::<ServeAdapter<KV>>(SimpleMethod::PUT, "/auth/v1/admin/delegated-admins/:id");
        app.route::<ServeAdapter<KV>>(SimpleMethod::DELETE, "/auth/v1/admin/delegated-admins/:id");
        // Sign-in method and registration policy endpoints
        app.route::<ServeAdapter<KV>>(SimpleMethod::GET, "/api/auth/sign-in-methods");
        app.route::<ServeAdapter<KV>>(
            SimpleMethod::GET,
            "/api/auth/admin/security/sign-in-methods",
        );
        app.route::<ServeAdapter<KV>>(
            SimpleMethod::PUT,
            "/api/auth/admin/security/sign-in-methods",
        );
        app.route::<ServeAdapter<KV>>(
            SimpleMethod::GET,
            "/api/auth/tenants/:id/sign-in-methods",
        );
        app.route::<ServeAdapter<KV>>(
            SimpleMethod::PUT,
            "/api/auth/tenants/:id/sign-in-methods",
        );
        // SuperAdmin vault and social provider endpoints
        app.route::<ServeAdapter<KV>>(SimpleMethod::GET, "/api/auth/admin/vaults");
        app.route::<ServeAdapter<KV>>(SimpleMethod::GET, "/api/auth/admin/vault");
        app.route::<ServeAdapter<KV>>(SimpleMethod::POST, "/api/auth/admin/vault");
        app.route::<ServeAdapter<KV>>(SimpleMethod::PUT, "/api/auth/admin/vault");
        app.route::<ServeAdapter<KV>>(SimpleMethod::DELETE, "/api/auth/admin/vault");
        app.route::<ServeAdapter<KV>>(SimpleMethod::GET, "/api/auth/admin/vault/:key");
        app.route::<ServeAdapter<KV>>(SimpleMethod::PUT, "/api/auth/admin/vault/:key");
        app.route::<ServeAdapter<KV>>(SimpleMethod::DELETE, "/api/auth/admin/vault/:key");
        app.route::<ServeAdapter<KV>>(
            SimpleMethod::PUT,
            "/api/auth/admin/security/providers/:provider",
        );
        app.route::<ServeAdapter<KV>>(
            SimpleMethod::DELETE,
            "/api/auth/admin/security/providers/:provider",
        );
        // Per-tenant vault and social provider endpoints
        app.route::<ServeAdapter<KV>>(SimpleMethod::GET, "/api/auth/tenants/:id/vault");
        app.route::<ServeAdapter<KV>>(SimpleMethod::POST, "/api/auth/tenants/:id/vault");
        app.route::<ServeAdapter<KV>>(SimpleMethod::PUT, "/api/auth/tenants/:id/vault");
        app.route::<ServeAdapter<KV>>(SimpleMethod::DELETE, "/api/auth/tenants/:id/vault");
        app.route::<ServeAdapter<KV>>(SimpleMethod::GET, "/api/auth/tenants/:id/vault/:key");
        app.route::<ServeAdapter<KV>>(SimpleMethod::PUT, "/api/auth/tenants/:id/vault/:key");
        app.route::<ServeAdapter<KV>>(SimpleMethod::DELETE, "/api/auth/tenants/:id/vault/:key");
        app.route::<ServeAdapter<KV>>(
            SimpleMethod::PUT,
            "/api/auth/tenants/:id/providers/:provider",
        );
        app.route::<ServeAdapter<KV>>(
            SimpleMethod::DELETE,
            "/api/auth/tenants/:id/providers/:provider",
        );
    }

    /// Register the routes that exist only in development mode
    /// ([`IdpConfig::dev_mode`]). `http_app` calls this when the flag is on.
    #[cfg(not(target_family = "wasm"))]
    pub fn register_dev_routes(app: &mut HttpApp<Arc<dyn Serve>>) {
        app.route::<ServeAdapter<KV>>(SimpleMethod::POST, "/auth/v1/dev/register");
    }

    #[cfg(not(target_family = "wasm"))]
    #[must_use]
    pub fn http_app(self) -> HttpApp<Arc<dyn Serve>> {
        let prefix = self.route_prefix.clone();
        self.http_app_with_prefix(prefix)
    }

    /// Build the app with the OIDC routes under `prefix`. This registers the
    /// routes and sets [`route_prefix`](Self::with_route_prefix) in one call,
    /// so the upstream callback URL uses the same prefix. Use it for a prefix
    /// other than [`DEFAULT_ROUTE_PREFIX`]; [`http_app`](Self::http_app) keeps
    /// the default.
    #[cfg(not(target_family = "wasm"))]
    #[must_use]
    pub fn http_app_with_prefix(self, prefix: impl Into<String>) -> HttpApp<Arc<dyn Serve>> {
        let prefix = prefix.into();
        let mut app = HttpApp::new_serve();
        // The app context carries this server's ctx, so every handler reads the
        // clock the host chose.
        app.ctx = self.ctx;
        let dev_mode = self.config.dev_mode;
        app.ctx.store(self.config);
        // Stored as `Arc<HandlerStorage<KV>>`; `ServeAdapter::create` looks up
        // exactly that type.
        app.ctx.store(self.storage);
        if self.social_enabled {
            app.ctx.store(SocialLoginEnabled(true));
        }
        if let Some(sink) = self.audit_sink {
            app.ctx.store(sink);
        }
        if let Some(publisher) = self.security_event_publisher {
            app.ctx.store(publisher);
        }
        if let Some(service) = self.provider_service {
            // Stored as `Arc<ProviderService<dyn QueryStore>>`; the adapter
            // looks up exactly that type.
            app.ctx.store(service);
        }
        if let Some(sender) = self.email_sender {
            app.ctx.store(sender);
        }
        // The handlers build the upstream callback URL from this prefix.
        app.ctx.store(RoutePrefix(prefix.clone()));
        Self::register_routes(&mut app, &prefix);
        if dev_mode {
            tracing::warn!(
                "IdP dev_mode is on: POST /auth/v1/dev/register is served. \
                 Do not use dev_mode in production."
            );
            Self::register_dev_routes(&mut app);
        }
        app
    }

    #[cfg(not(target_family = "wasm"))]
    #[must_use]
    pub fn server(self, addr: &str) -> foundation_http::native::server::HttpServer {
        self.http_app().server(addr)
    }

    #[cfg(not(target_family = "wasm"))]
    pub fn server_with_config(
        self,
        addr: &str,
        config: foundation_http::native::server::ServerConfig,
    ) -> foundation_http::native::server::HttpServer {
        self.http_app().server_with_config(addr, config)
    }
}
