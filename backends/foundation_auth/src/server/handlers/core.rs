use std::sync::Arc;

use foundation_http::shared::context::Ctx;
use foundation_http::SimpleIncomingRequest;

use crate::shared::clock::now_millis;

use super::multitenancy;
use super::policy::{CallerIdentity, CredentialKind, RouteAccessPolicy};
use super::provider_admin::{self, CreateProviderRequest, SetSecretRequest};
use super::routes::{route_for, Route};
use super::sign_in_policy;
use super::vault;
use crate::shared::credential_store::KvCredentialStore;
use foundation_email::{EmailAddress, EmailMessage, EmailSender};
use foundation_netio::shared::http::SendSafeBody;
use serde::{Deserialize, Serialize};
use tracing::{debug, error, info, warn};

use super::super::config::{normalize_origin, IdpConfig};
use super::super::models::{DeviceCode, PendingLogin, RegistrationMode, SignInMethod, User};
use super::super::services::provisioning_service::ProvisioningService;
use super::super::services::user_service;
use super::super::services::{
    AuditOutcome, AuditRecord, AuditSink, AuthVaultService, EmailLoginError, EmailLoginService,
    MfaService, NoopSecurityEventPublisher, PendingSignInStore, ProviderService,
    SecurityEventPublisher, SecurityEventsService, SessionService, SignInPolicyService,
    SqlAuditSink, TosAcceptError, TosService, WebAuthnService,
};
use super::super::services::{
    PasskeyLoginFinishRequest, PasskeyLoginStartRequest, WebAuthnAuthFinishRequest,
    WebAuthnRegisterFinishRequest,
};
use super::super::services::{PowService, PowSolution};
use super::super::services::{TokenService, TokenServiceError};
use super::super::storage::{
    self, find_client_by_id, update_user_lockout, HandlerStorage, StorageOpError,
};
use foundation_db::core::storage_provider::{DataValue, QueryStore, SqlRow};
use foundation_db::{KeyValueStore, MemoryStorage};
use futures_lite::StreamExt;

use crate::shared::auth_session::UpstreamAuthSession;
use crate::shared::jwks::JwksManager;
use crate::shared::oauth_token::OAuthToken;
use crate::shared::provider::{ProviderMapping, ProviderType, UpstreamProvider};
use crate::shared::upstream_client::UpstreamOidcClient;

/// Typed response from a handler — carries HTTP status code, body, and headers.
#[derive(Debug)]
pub struct HandlerResponse {
    pub status: u16,
    pub body: serde_json::Value,
    pub headers: Vec<(String, String)>,
}

impl HandlerResponse {
    #[must_use]
    pub fn ok(body: serde_json::Value) -> Self {
        Self {
            status: 200,
            body,
            headers: vec![],
        }
    }
    #[must_use]
    pub fn accepted(body: serde_json::Value) -> Self {
        Self {
            status: 202,
            body,
            headers: vec![],
        }
    }
    /// Build a 302 redirect. The body is empty; `Location` is set from `url`.
    #[must_use]
    pub fn redirect(url: &str) -> Self {
        Self {
            status: 302,
            body: serde_json::json!({}),
            headers: vec![("Location".to_string(), url.to_string())],
        }
    }
    /// Build a structured JSON error response with an HTTP status and machine-readable code.
    #[must_use]
    pub fn error(status: u16, code: &str, description: impl Into<String>) -> Self {
        Self {
            status,
            body: serde_json::json!({
                "error": code,
                "error_description": description.into(),
            }),
            headers: vec![],
        }
    }
}

#[derive(Debug, Serialize)]
pub struct OidcDiscoveryDocument {
    pub issuer: String,
    pub authorization_endpoint: String,
    pub token_endpoint: String,
    pub userinfo_endpoint: String,
    pub jwks_uri: String,
    pub introspection_endpoint: String,
    pub device_authorization_endpoint: String,
    pub response_types_supported: Vec<String>,
    pub grant_types_supported: Vec<String>,
    pub subject_types_supported: Vec<String>,
    pub id_token_signing_alg_values_supported: Vec<String>,
    pub scopes_supported: Vec<String>,
    pub token_endpoint_auth_methods_supported: Vec<String>,
    pub code_challenge_methods_supported: Vec<String>,
}

impl OidcDiscoveryDocument {
    #[must_use]
    pub fn from_config(config: &IdpConfig, prefix: &str) -> Self {
        let base = config.issuer_url.trim_end_matches('/');
        let p = prefix.trim_end_matches('/');
        Self {
            issuer: config.issuer_url.clone(),
            authorization_endpoint: format!("{base}{p}/authorize"),
            token_endpoint: format!("{base}{p}/token"),
            userinfo_endpoint: format!("{base}{p}/userinfo"),
            jwks_uri: format!("{base}{p}/.well-known/jwks.json"),
            introspection_endpoint: format!("{base}{p}/introspect"),
            device_authorization_endpoint: format!("{base}{p}/device/authorize"),
            response_types_supported: vec!["code".into()],
            grant_types_supported: vec![
                "authorization_code".into(),
                "refresh_token".into(),
                "client_credentials".into(),
                "urn:ietf:params:oauth:grant-type:device_code".into(),
            ],
            subject_types_supported: vec!["public".into()],
            id_token_signing_alg_values_supported: vec!["EdDSA".into()],
            scopes_supported: vec!["openid".into(), "profile".into(), "email".into()],
            token_endpoint_auth_methods_supported: vec!["client_secret_post".into(), "none".into()],
            code_challenge_methods_supported: vec!["S256".into()],
        }
    }
}

#[derive(Debug, Serialize)]
pub struct TokenResponse {
    pub access_token: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub id_token: String,
    pub token_type: String,
    pub expires_in: u64,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub refresh_token: String,
    pub scope: String,
}

#[derive(Debug, Serialize)]
pub struct DeviceAuthResponse {
    pub device_code: String,
    pub user_code: String,
    pub verification_uri: String,
    pub verification_uri_complete: String,
    pub expires_in: u64,
    pub interval: u32,
}

/// Login request body for POST /auth/v1/oidc/authorize
#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub email: Option<String>,
    pub password: Option<String>,
    pub client_id: Option<String>,
    pub redirect_uri: Option<String>,
    #[serde(default)]
    pub tenant_id: Option<String>,
    #[serde(default)]
    pub tenant: Option<String>,
    /// Ignored. A user with a TOTP secret gets a `mfa_required` challenge and
    /// sends the code to `POST /auth/v1/mfa`. A code in the login body would
    /// let a caller guess codes with no per-challenge limit.
    pub totp: Option<String>,
}

/// MFA request body for POST /auth/v1/mfa
#[derive(Debug, Deserialize)]
pub struct MfaRequest {
    pub challenge_id: Option<String>,
    pub code: Option<String>,
}

/// Registration request body for POST /auth/v1/users/register
#[derive(Debug, Deserialize)]
pub struct RegisterRequest {
    pub email: Option<String>,
    pub password: Option<String>,
    pub preferred_username: Option<String>,
    pub given_name: Option<String>,
    pub family_name: Option<String>,
    pub user_values: Option<serde_json::Value>,
    pub redirect_uri: Option<String>,
    pub pow: Option<String>,
    #[serde(default)]
    pub client_id: Option<String>,
    #[serde(default)]
    pub tenant_id: Option<String>,
    #[serde(default)]
    pub tenant: Option<String>,
}

/// Password reset request body for POST `/auth/v1/users/request_reset`
#[derive(Debug, Deserialize)]
pub struct PasswordResetRequest {
    pub email: Option<String>,
    pub redirect_uri: Option<String>,
}

/// Password set body for PUT /auth/v1/users/{id}/reset
#[derive(Debug, Deserialize)]
pub struct PasswordSetRequest {
    pub password: Option<String>,
    pub code: Option<String>,
}

/// Change password request body
#[derive(Debug, Deserialize)]
pub struct ChangePasswordRequest {
    pub current_password: Option<String>,
    pub new_password: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct TokenRequest {
    pub grant_type: String,
    pub code: Option<String>,
    pub redirect_uri: Option<String>,
    pub client_id: Option<String>,
    pub client_secret: Option<String>,
    pub code_verifier: Option<String>,
    pub refresh_token: Option<String>,
    pub scope: Option<String>,
    pub device_code: Option<String>,
}

#[derive(Debug)]
pub enum IdpError {
    Internal(String),
    BadRequest(String),
    Unauthorized(String),
    Forbidden(String),
    NotFound(String),
    Conflict(String),
    Locked(i64),
    TooManyRequests(i64),
    /// The request body is larger than `IdpConfig::max_request_body_bytes`.
    PayloadTooLarge(usize),
    /// Required audit logging failed before executing a mutation.
    AuditUnavailable(String),
    /// An optional backing service (for example email delivery or provider
    /// management) is unavailable or not configured.
    ServiceUnavailable(String),
}

impl core::fmt::Display for IdpError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Internal(s) => write!(f, "Internal error: {s}"),
            Self::BadRequest(s) => write!(f, "Bad request: {s}"),
            Self::Unauthorized(s) => write!(f, "Unauthorized: {s}"),
            Self::Forbidden(s) => write!(f, "Forbidden: {s}"),
            Self::NotFound(s) => write!(f, "Not found: {s}"),
            Self::Conflict(s) => write!(f, "Conflict: {s}"),
            Self::Locked(ts) => write!(f, "Account locked until {ts}"),
            Self::TooManyRequests(ts) => write!(f, "Too many requests, retry after {ts}"),
            Self::PayloadTooLarge(limit) => write!(f, "Request body larger than {limit} bytes"),
            Self::AuditUnavailable(s) => write!(f, "Audit log unavailable: {s}"),
            Self::ServiceUnavailable(s) => write!(f, "Service unavailable: {s}"),
        }
    }
}

impl std::error::Error for IdpError {}

impl From<EmailLoginError> for IdpError {
    fn from(err: EmailLoginError) -> Self {
        match err {
            EmailLoginError::InvalidInput(msg) => Self::BadRequest(msg),
            EmailLoginError::EmailUnavailable(msg) => Self::ServiceUnavailable(msg),
            EmailLoginError::InvalidOrExpired => {
                Self::Unauthorized("Invalid or expired token or code".into())
            }
            EmailLoginError::MaxAttemptsExceeded(ts) => Self::TooManyRequests(ts),
            EmailLoginError::AccountDisabled => {
                Self::Unauthorized("Account is disabled or deleted".into())
            }
            EmailLoginError::AccountLocked(ts) => Self::Locked(ts),
            EmailLoginError::Internal(msg) => Self::Internal(msg),
        }
    }
}

impl From<StorageOpError> for IdpError {
    fn from(e: StorageOpError) -> Self {
        match e {
            StorageOpError::NotFound(s) => Self::NotFound(s),
            StorageOpError::Query(s) | StorageOpError::Parse(s) => Self::Internal(s),
        }
    }
}

impl From<TokenServiceError> for IdpError {
    fn from(e: TokenServiceError) -> Self {
        match e {
            TokenServiceError::SigningFailed(s)
            | TokenServiceError::Storage(s)
            | TokenServiceError::Env(s) => Self::Internal(s),
            TokenServiceError::InvalidToken => Self::BadRequest("Invalid token".into()),
        }
    }
}

pub struct IdpHandlerCore<KV: KeyValueStore + Clone = MemoryStorage> {
    config: Arc<IdpConfig>,
    storage: Arc<HandlerStorage<KV>>,
    ctx: Ctx,
    token_service: Arc<TokenService>,
    pow_service: Arc<PowService<KV>>,
    webauthn_service: Arc<WebAuthnService<HandlerStorage<KV>, KV>>,
    tos_service: Arc<TosService<KV>>,
    mfa_service: Arc<MfaService<KV>>,
    session_service: Arc<SessionService<KvCredentialStore<KV>>>,
    /// Shared KV-backed store for pending upstream social sign-in flows.
    pending_sign_in_store: PendingSignInStore<KV>,
    /// Whether social login routes are enabled for this server.
    social_login_enabled: bool,
    /// Fail-closed audit sink invoked before mutating handlers execute.
    audit_sink: Arc<dyn AuditSink>,
    /// Signs and publishes RFC 8417 Security Event Tokens.
    security_events: Arc<SecurityEventsService>,
    /// The path prefix the OIDC routes are registered under. The upstream
    /// callback URL uses it, so it must match the registered routes.
    route_prefix: String,
    /// Decrypts an upstream client secret at the token exchange. A provider
    /// with a secret needs it; a public client works without it.
    provider_service: Option<Arc<ProviderService<dyn QueryStore>>>,
    /// Optional transactional email sender for magic links, email one-time
    /// passwords (OTPs), and password reset delivery.
    email_sender: Option<Arc<dyn EmailSender>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct PasswordResetRecord {
    user_id: String,
    expires_at: i64,
}

impl<KV: KeyValueStore + Clone> IdpHandlerCore<KV> {
    /// The context this core reads its time and resources from.
    #[must_use]
    pub fn ctx(&self) -> Ctx {
        self.ctx.clone()
    }

    /// Build the handlers over a config and storage.
    ///
    /// # Panics
    ///
    /// Panics if `IdpConfig::session_key` is shorter than 32 bytes
    /// (`IdpServer::try_new` checks it and returns an error instead).
    #[must_use]
    pub fn new(config: Arc<IdpConfig>, storage: Arc<HandlerStorage<KV>>, ctx: Ctx) -> Self {
        let cache = storage.cache.clone();
        let token_service = Arc::new(TokenService::new(Arc::clone(&config), ctx.clone()));
        let pow_service = Arc::new(PowService::new(cache.clone(), 22, 300, 600, ctx.clone()));
        let webauthn_service = Arc::new(WebAuthnService::new(
            Arc::clone(&config),
            Arc::clone(&storage),
            cache,
            ctx.clone(),
        ));
        let tos_service = Arc::new(TosService::new(Arc::clone(&storage), ctx.clone()));
        let mfa_service = Arc::new(
            MfaService::new(Arc::clone(&storage), config.totp_keys.clone(), ctx.clone())
                .with_algorithm(config.totp_algorithm),
        );
        // Sessions live in the cache the rest of the IdP uses, signed with the
        // configured key: every route (every handler instance) sees the same
        // sessions, and they survive a restart when the cache is persistent.
        let session_service = Arc::new(
            SessionService::over_store(
                KvCredentialStore::new(storage.cache.clone()),
                crate::shared::session::SessionConfig {
                    secure_cookies: config.secure_cookies,
                    ..Default::default()
                },
                &config.session_key,
                ctx.clone(),
            )
            .expect("IdpConfig::session_key must be at least 32 bytes"),
        );
        let pending_sign_in_store = PendingSignInStore::new(storage.cache.clone());
        let audit_sink: Arc<dyn AuditSink> = Arc::new(SqlAuditSink::new(
            Arc::clone(&storage.query_store),
            ctx.clone(),
        ));
        let security_events = Arc::new(SecurityEventsService::new(
            Arc::clone(&config),
            Arc::new(NoopSecurityEventPublisher),
            ctx.clone(),
        ));
        Self {
            config,
            storage,
            ctx,
            token_service,
            pow_service,
            webauthn_service,
            tos_service,
            mfa_service,
            session_service,
            pending_sign_in_store,
            social_login_enabled: false,
            audit_sink,
            security_events,
            route_prefix: crate::server::idp_server::DEFAULT_ROUTE_PREFIX.to_string(),
            provider_service: None,
            email_sender: None,
        }
    }

    /// Replace the audit sink used by the fail-closed audit door.
    #[must_use]
    pub fn with_audit_sink(mut self, sink: Arc<dyn AuditSink>) -> Self {
        self.audit_sink = sink;
        self
    }

    /// Replace the publisher used to emit RFC 8417 Security Event Tokens.
    #[must_use]
    pub fn with_security_event_publisher(
        mut self,
        publisher: Arc<dyn SecurityEventPublisher>,
    ) -> Self {
        self.security_events = Arc::new(SecurityEventsService::new(
            Arc::clone(&self.config),
            publisher,
            self.ctx.clone(),
        ));
        self
    }

    /// Enable or disable social login routes backed by [`PendingSignInStore`].
    #[must_use]
    pub fn with_social_login_enabled(mut self, enabled: bool) -> Self {
        self.social_login_enabled = enabled;
        self
    }

    /// Set the path prefix the OIDC routes are registered under. The handlers
    /// build the upstream callback URL from it. Default `"/idp"`.
    #[must_use]
    pub fn with_route_prefix(mut self, prefix: impl Into<String>) -> Self {
        self.route_prefix = prefix.into();
        self
    }

    /// Use this provider service to decrypt an upstream client secret at the
    /// token exchange.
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

    /// Use this session service (shared by all routes) to create and read
    /// login sessions.
    #[must_use]
    pub fn with_session_service(
        mut self,
        sessions: Arc<SessionService<KvCredentialStore<KV>>>,
    ) -> Self {
        self.session_service = sessions;
        self
    }

    /// Enable social login routes.
    ///
    /// Kept for API compatibility; pending upstream state is stored in the
    /// shared [`PendingSignInStore`] over `HandlerStorage::cache`.
    #[must_use]
    pub fn with_social_login(
        mut self,
        _store: Arc<crate::shared::auth_session::memory::MemoryAuthSessionStore>,
    ) -> Self {
        self.social_login_enabled = true;
        self
    }

    /// The server configuration.
    #[must_use]
    pub fn config(&self) -> &IdpConfig {
        &self.config
    }

    /// Discovery.
    ///
    /// # Errors
    ///
    /// Returns [`IdpError`] if the request is not valid or a storage or service call fails.
    pub fn discovery(
        &self,
        _ctx: &Ctx,
        _req: &SimpleIncomingRequest,
    ) -> Result<HandlerResponse, IdpError> {
        let doc = OidcDiscoveryDocument::from_config(&self.config, "/idp");
        let body = serde_json::to_value(&doc).map_err(|e| IdpError::Internal(e.to_string()))?;
        Ok(HandlerResponse::ok(body))
    }

    /// Jwks.
    ///
    /// # Errors
    ///
    /// Returns [`IdpError`] if the request is not valid or a storage or service call fails.
    pub fn jwks(
        &self,
        _ctx: &Ctx,
        _req: &SimpleIncomingRequest,
    ) -> Result<HandlerResponse, IdpError> {
        let public_pem = self
            .config
            .signing_key
            .public_key_pem()
            .map_err(|e| IdpError::Internal(e.to_string()))?;
        Ok(HandlerResponse::ok(serde_json::json!({
            "keys": [{ "kty": "OKP", "crv": "Ed25519", "use": "sig", "kid": "default", "alg": "EdDSA", "x": public_pem }]
        })))
    }

    /// Authorize.
    ///
    /// Validates the client, redirect URI, scope, optional audience, and PKCE
    /// challenge. When a valid active browser session cookie is present, it
    /// stores an authorization code and returns a `302` redirect. Otherwise it
    /// returns `200` with `status: "login_required"`.
    ///
    /// # Errors
    ///
    /// Returns [`IdpError`] if the request is not valid or a storage or service call fails.
    #[tracing::instrument(skip_all)]
    pub async fn authorize(
        &self,
        _ctx: &Ctx,
        req: &SimpleIncomingRequest,
    ) -> Result<HandlerResponse, IdpError> {
        let url = &req.request_url.url;
        let query = extract_query(url);
        let client_id = query_param(&query, "client_id")
            .ok_or_else(|| IdpError::BadRequest("Missing client_id".into()))?;
        let redirect_uri = query_param(&query, "redirect_uri")
            .ok_or_else(|| IdpError::BadRequest("Missing redirect_uri".into()))?;
        let response_type = query_param(&query, "response_type")
            .ok_or_else(|| IdpError::BadRequest("Missing response_type".into()))?;
        let scope = query_param(&query, "scope").unwrap_or("openid");
        let state = query_param(&query, "state").unwrap_or("");
        let code_challenge = query_param(&query, "code_challenge");
        let nonce = query_param(&query, "nonce");
        let audience = query_param(&query, "audience").or_else(|| query_param(&query, "resource"));

        if response_type != "code" {
            return Err(IdpError::BadRequest("response_type must be 'code'".into()));
        }

        let client = find_client_by_id(self.storage.query_store.as_ref(), client_id)
            .await?
            .ok_or_else(|| IdpError::BadRequest("Unknown client_id".into()))?;
        if !client.allows_redirect(redirect_uri) {
            return Err(IdpError::BadRequest("redirect_uri not allowed".into()));
        }
        if !scope.is_empty() && !client.allows_scope(scope) {
            return Err(IdpError::Forbidden("scope not allowed for client".into()));
        }
        if let Some(aud) = audience {
            if !client.allows_audience(aud) {
                return Err(IdpError::Forbidden(
                    "audience not allowed for client".into(),
                ));
            }
        }
        if self.config.require_pkce && code_challenge.is_none() {
            return Err(IdpError::BadRequest("PKCE code_challenge required".into()));
        }

        let cookie_name = self.session_service.token_cookie_name();
        if let Some(token) = request_cookie(req, cookie_name) {
            if let Some(session) = self
                .session_service
                .get_session(&token)
                .await
                .map_err(|e| IdpError::Internal(e.to_string()))?
            {
                if let Some(user) =
                    storage::find_user_by_id(self.storage.query_store.as_ref(), &session.user_id)
                        .await?
                {
                    if user.is_deleted() || user.is_disabled() {
                        return Err(IdpError::Unauthorized(
                            "Account is disabled or deleted".into(),
                        ));
                    }
                    if user.is_locked(&self.ctx) {
                        return Err(IdpError::Locked(user.locked_until.unwrap_or(0)));
                    }
                    let auth_code = crate::server::models::AuthorizationCode::new(
                        user.id,
                        client.id,
                        redirect_uri.to_string(),
                        code_challenge.map(String::from),
                        scope.to_string(),
                        nonce.map(String::from),
                        self.config.auth_code_ttl,
                        &self.ctx,
                    )
                    .map_err(|e| IdpError::Internal(e.to_string()))?;
                    storage::store_auth_code(self.storage.query_store.as_ref(), &auth_code).await?;
                    let sep = if redirect_uri.contains('?') { '&' } else { '?' };
                    let mut target = format!(
                        "{redirect_uri}{sep}code={}",
                        urlencoding::encode(&auth_code.code)
                    );
                    if !state.is_empty() {
                        target.push_str("&state=");
                        target.push_str(&urlencoding::encode(state));
                    }
                    debug!(client_id = %client_id, "issued authorization code from browser session");
                    return Ok(HandlerResponse::redirect(&target));
                }
            }
        }

        let return_to = url;
        Ok(HandlerResponse::ok(serde_json::json!({
            "status": "login_required",
            "login_url": "/auth/v1/oidc/authorize",
            "return_to": return_to,
            "client_id": client_id,
            "client_name": client.name,
        })))
    }

    /// Token.
    ///
    /// # Errors
    ///
    /// Returns [`IdpError`] if the request is not valid or a storage or service call fails.
    pub async fn token(
        &self,
        _ctx: &Ctx,
        req: &SimpleIncomingRequest,
    ) -> Result<HandlerResponse, IdpError> {
        let body = extract_body_text(req.body.as_ref());
        let pairs = parse_form_urlencoded(&body);
        let grant_type = pairs
            .get("grant_type")
            .ok_or_else(|| IdpError::BadRequest("Missing grant_type".into()))?;

        match grant_type.as_str() {
            "authorization_code" => self.token_auth_code(&pairs).await,
            "refresh_token" => self.token_refresh(&pairs).await,
            "client_credentials" => self.token_client_credentials(&pairs).await,
            other => Err(IdpError::BadRequest(format!(
                "Unsupported grant_type: {other}"
            ))),
        }
    }

    async fn token_auth_code(
        &self,
        pairs: &std::collections::HashMap<String, String>,
    ) -> Result<HandlerResponse, IdpError> {
        let code = pairs
            .get("code")
            .ok_or_else(|| IdpError::BadRequest("Missing code".into()))?;
        let redirect_uri = pairs
            .get("redirect_uri")
            .ok_or_else(|| IdpError::BadRequest("Missing redirect_uri".into()))?;
        let client_id = pairs
            .get("client_id")
            .ok_or_else(|| IdpError::BadRequest("Missing client_id".into()))?;
        let client_secret = pairs
            .get("client_secret")
            .ok_or_else(|| IdpError::BadRequest("Missing client_secret".into()))?;
        let code_verifier = pairs.get("code_verifier");

        let client = find_client_by_id(self.storage.query_store.as_ref(), client_id)
            .await?
            .ok_or_else(|| IdpError::Unauthorized("Invalid client".into()))?;
        if !client.verify_secret(client_secret) {
            return Err(IdpError::Unauthorized("Invalid client_secret".into()));
        }

        let auth_code = storage::find_auth_code(self.storage.query_store.as_ref(), code)
            .await?
            .ok_or_else(|| IdpError::BadRequest("Invalid or expired authorization code".into()))?;
        if auth_code.is_expired(&self.ctx) {
            return Err(IdpError::BadRequest(
                "Authorization code has expired".into(),
            ));
        }
        if auth_code.client_id != client.id || auth_code.redirect_uri != *redirect_uri {
            return Err(IdpError::BadRequest("Code mismatch".into()));
        }
        if let Some(verifier) = code_verifier {
            if !auth_code.verify_pkce(verifier) {
                return Err(IdpError::BadRequest("PKCE code_verifier mismatch".into()));
            }
        }

        if !auth_code.scope.is_empty() && !client.allows_scope(&auth_code.scope) {
            return Err(IdpError::Forbidden("scope not allowed for client".into()));
        }
        let audience = match pairs.get("audience").or_else(|| pairs.get("resource")) {
            Some(aud) if !client.allows_audience(aud) => {
                return Err(IdpError::Forbidden(
                    "audience not allowed for client".into(),
                ));
            }
            Some(aud) => aud.as_str(),
            None => client.id.as_str(),
        };

        storage::delete_auth_code(self.storage.query_store.as_ref(), &auth_code.code).await?;

        let user = storage::find_user_by_id(self.storage.query_store.as_ref(), &auth_code.user_id)
            .await?
            .ok_or_else(|| IdpError::Internal("User not found for auth code".into()))?;
        ensure_user_active(&user, &self.ctx)?;

        let token_pair = self.token_service.generate_tokens_with_audience(
            &user,
            &client,
            &auth_code.scope,
            auth_code.nonce.as_deref(),
            audience,
        )?;

        Ok(HandlerResponse::ok(serde_json::json!({
            "access_token": token_pair.access_token,
            "token_type": "Bearer",
            "expires_in": token_pair.expires_in,
            "refresh_token": token_pair.refresh_token,
            "id_token": token_pair.id_token,
            "scope": token_pair.scope,
        })))
    }

    async fn token_refresh(
        &self,
        pairs: &std::collections::HashMap<String, String>,
    ) -> Result<HandlerResponse, IdpError> {
        let refresh_token = pairs
            .get("refresh_token")
            .ok_or_else(|| IdpError::BadRequest("Missing refresh_token".into()))?;
        let client_id = pairs
            .get("client_id")
            .ok_or_else(|| IdpError::BadRequest("Missing client_id".into()))?;
        let client_secret = pairs
            .get("client_secret")
            .ok_or_else(|| IdpError::BadRequest("Missing client_secret".into()))?;

        let client = find_client_by_id(self.storage.query_store.as_ref(), client_id)
            .await?
            .ok_or_else(|| IdpError::Unauthorized("Invalid client".into()))?;
        if !client.verify_secret(client_secret) {
            return Err(IdpError::Unauthorized("Invalid client_secret".into()));
        }

        let audience = match pairs.get("audience").or_else(|| pairs.get("resource")) {
            Some(aud) if !client.allows_audience(aud) => {
                return Err(IdpError::Forbidden(
                    "audience not allowed for client".into(),
                ));
            }
            Some(aud) => aud.as_str(),
            None => client.id.as_str(),
        };

        let token_hash = TokenService::hash_refresh_token(refresh_token);
        let rt =
            storage::find_refresh_token_by_hash(self.storage.query_store.as_ref(), &token_hash)
                .await?
                .ok_or_else(|| IdpError::Unauthorized("Invalid refresh token".into()))?;
        if rt.is_expired(&self.ctx) {
            return Err(IdpError::Unauthorized("Refresh token expired".into()));
        }
        if rt.is_rotated() {
            return Err(IdpError::Unauthorized("Refresh token already used".into()));
        }

        let user = storage::find_user_by_id(self.storage.query_store.as_ref(), &rt.user_id)
            .await?
            .ok_or_else(|| IdpError::Unauthorized("User not found".into()))?;
        ensure_user_active(&user, &self.ctx)?;

        storage::mark_refresh_token_rotated(
            self.storage.query_store.as_ref(),
            &token_hash,
            &self.ctx,
        )
        .await?;

        // We don't have scope on RefreshToken — use "openid" as default
        let token_pair = self
            .token_service
            .generate_tokens_with_audience(&user, &client, "openid", None, audience)?;

        Ok(HandlerResponse::ok(serde_json::json!({
            "access_token": token_pair.access_token,
            "token_type": "Bearer",
            "expires_in": token_pair.expires_in,
            "refresh_token": token_pair.refresh_token,
            "id_token": token_pair.id_token,
            "scope": "openid",
        })))
    }

    async fn token_client_credentials(
        &self,
        pairs: &std::collections::HashMap<String, String>,
    ) -> Result<HandlerResponse, IdpError> {
        let client_id = pairs
            .get("client_id")
            .ok_or_else(|| IdpError::BadRequest("Missing client_id".into()))?;
        let client_secret = pairs
            .get("client_secret")
            .ok_or_else(|| IdpError::BadRequest("Missing client_secret".into()))?;
        let scope = pairs.get("scope").map_or("", std::string::String::as_str);

        let client = find_client_by_id(self.storage.query_store.as_ref(), client_id)
            .await?
            .ok_or_else(|| IdpError::Unauthorized("Invalid client".into()))?;
        if !client.verify_secret(client_secret) {
            return Err(IdpError::Unauthorized("Invalid client_secret".into()));
        }
        if !scope.is_empty() && !client.allows_scope(scope) {
            return Err(IdpError::Forbidden("scope not allowed for client".into()));
        }
        let audience = match pairs.get("audience").or_else(|| pairs.get("resource")) {
            Some(aud) if !client.allows_audience(aud) => {
                return Err(IdpError::Forbidden(
                    "audience not allowed for client".into(),
                ));
            }
            Some(aud) => aud.as_str(),
            None => client.id.as_str(),
        };

        let token_pair = self
            .token_service
            .generate_client_credentials_tokens_with_audience(&client, scope, audience)?;
        Ok(HandlerResponse::ok(serde_json::json!({
            "access_token": token_pair.access_token,
            "token_type": "Bearer",
            "expires_in": token_pair.expires_in,
            "scope": token_pair.scope,
        })))
    }

    /// Userinfo.
    ///
    /// # Errors
    ///
    /// Returns [`IdpError`] if the request is not valid or a storage or service call fails.
    pub fn userinfo(
        &self,
        _ctx: &Ctx,
        req: &SimpleIncomingRequest,
    ) -> Result<HandlerResponse, IdpError> {
        let auth_header = req
            .headers
            .iter()
            .find(|(k, _)| header_name_eq(k, "authorization"))
            .and_then(|(_, v)| v.first());

        let token = auth_header
            .and_then(|v| v.strip_prefix("Bearer "))
            .ok_or_else(|| IdpError::Unauthorized("Bearer token required".into()))?;

        let claims = self
            .token_service
            .verify_access_token(token)
            .map_err(|_| IdpError::Unauthorized("Invalid or expired token".into()))?;
        let iss = claims.get("iss").and_then(|v| v.as_str()).unwrap_or("");
        if iss != self.config.issuer_url {
            return Err(IdpError::Unauthorized("Invalid token issuer".into()));
        }

        let scope = claims.get("scope").and_then(|v| v.as_str()).unwrap_or("");
        if !scope.split_whitespace().any(|s| s == "openid") {
            return Err(IdpError::Forbidden("Missing openid scope".into()));
        }

        let sub = claims.get("sub").and_then(|v| v.as_str()).unwrap_or("");
        let email = claims.get("email").and_then(|v| v.as_str()).unwrap_or("");
        Ok(HandlerResponse::ok(
            serde_json::json!({ "sub": sub, "email": email }),
        ))
    }

    /// Introspect.
    ///
    /// # Errors
    ///
    /// Returns [`IdpError`] if the request is not valid or a storage or service call fails.
    pub fn introspect(
        &self,
        _ctx: &Ctx,
        req: &SimpleIncomingRequest,
    ) -> Result<HandlerResponse, IdpError> {
        let body = extract_body_text(req.body.as_ref());
        let pairs = parse_form_urlencoded(&body);
        let token = pairs
            .get("token")
            .ok_or_else(|| IdpError::BadRequest("Missing token".into()))?;

        match self.token_service.verify_access_token(token) {
            Ok(claims) => {
                let exp = claims
                    .get("exp")
                    .and_then(serde_json::Value::as_u64)
                    .unwrap_or(0);
                let iat = claims
                    .get("iat")
                    .and_then(serde_json::Value::as_u64)
                    .unwrap_or(0);
                let sub = claims.get("sub").and_then(|v| v.as_str()).unwrap_or("");
                let client_id = claims
                    .get("client_id")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                let scope = claims.get("scope").and_then(|v| v.as_str()).unwrap_or("");
                Ok(HandlerResponse::ok(serde_json::json!({
                    "active": true,
                    "sub": sub,
                    "client_id": client_id,
                    "scope": scope,
                    "exp": exp,
                    "iat": iat,
                })))
            }
            Err(_) => Ok(HandlerResponse::ok(serde_json::json!({ "active": false }))),
        }
    }

    /// Device authorize.
    ///
    /// # Errors
    ///
    /// Returns [`IdpError`] if the request is not valid or a storage or service call fails.
    pub async fn device_authorize(
        &self,
        _ctx: &Ctx,
        req: &SimpleIncomingRequest,
    ) -> Result<HandlerResponse, IdpError> {
        let body = extract_body_text(req.body.as_ref());
        let pairs = parse_form_urlencoded(&body);
        let client_id = pairs
            .get("client_id")
            .ok_or_else(|| IdpError::BadRequest("Missing client_id".into()))?;
        let scope = pairs
            .get("scope")
            .map_or("openid", std::string::String::as_str);

        let client = find_client_by_id(self.storage.query_store.as_ref(), client_id)
            .await?
            .ok_or_else(|| IdpError::BadRequest("Unknown client_id".into()))?;

        let device_code = DeviceCode::new(
            client.id.clone(),
            scope.to_string(),
            self.config.device_code_ttl,
            self.config.device_code_interval,
            &self.ctx,
        )
        .map_err(|e| IdpError::Internal(e.to_string()))?;
        storage::store_device_code(self.storage.query_store.as_ref(), &device_code).await?;

        let base = self.config.issuer_url.trim_end_matches('/');
        Ok(HandlerResponse::ok(serde_json::json!({
            "device_code": device_code.device_code,
            "user_code": device_code.user_code,
            "verification_uri": format!("{base}/device"),
            "verification_uri_complete": format!("{base}/device?code={}", device_code.user_code),
            "expires_in": self.config.device_code_ttl.as_secs(),
            "interval": self.config.device_code_interval,
        })))
    }

    // ─── F02: Login + MFA + Logout ─────────────────────────────────────────────

    fn sign_in_policy_service(&self) -> SignInPolicyService {
        SignInPolicyService::new(Arc::clone(&self.storage.query_store), self.ctx.clone())
    }

    fn vault_service(&self) -> AuthVaultService {
        AuthVaultService::new(
            Arc::clone(&self.storage.query_store),
            self.config.vault_keys.clone(),
            self.ctx.clone(),
        )
    }

    async fn resolve_social_provider(
        &self,
        tenant_id: Option<&str>,
        provider_id: &str,
    ) -> Result<UpstreamProvider, IdpError> {
        let mut provider = if let Some(tid) = tenant_id {
            lookup_tenant_upstream_provider(self.storage.query_store.as_ref(), tid, provider_id)
                .await
                .map_err(|e| IdpError::Internal(format!("tenant provider lookup: {e}")))?
                .ok_or_else(|| {
                    IdpError::NotFound(format!(
                        "unknown provider '{provider_id}' for tenant '{tid}'"
                    ))
                })?
        } else {
            lookup_upstream_provider(self.storage.query_store.as_ref(), provider_id)
                .await
                .map_err(|e| IdpError::Internal(format!("provider lookup: {e}")))?
                .ok_or_else(|| IdpError::NotFound(format!("unknown provider: {provider_id}")))?
        };
        if !provider.is_active {
            return Err(IdpError::Forbidden(format!(
                "provider {} is not active",
                provider.id
            )));
        }
        if self.config.vault_keys.active().is_some() {
            let scope = match tenant_id {
                Some(tid) => crate::server::models::VaultScope::tenant(tid)
                    .map_err(|e| IdpError::BadRequest(e.to_string()))?,
                None => crate::server::models::VaultScope::Platform,
            };
            let (_canonical, client_id_key, _secret_key) =
                crate::server::services::social_provider_vault_keys(&provider.id)
                    .map_err(|e| IdpError::BadRequest(e.to_string()))?;
            if let Some(cid) = self
                .vault_service()
                .get_secret_value(&scope, &client_id_key)
                .await
                .map_err(|e| IdpError::Internal(format!("vault client_id lookup: {e}")))?
            {
                provider.client_id = cid.to_string();
            }
        }
        Ok(provider)
    }

    async fn resolve_social_client_secret(
        &self,
        tenant_id: Option<&str>,
        provider: &UpstreamProvider,
    ) -> Result<Option<zeroize::Zeroizing<String>>, IdpError> {
        if self.config.vault_keys.active().is_some() {
            let (_cid, vault_secret) = self
                .vault_service()
                .resolve_social_credentials(tenant_id, &provider.id)
                .await
                .map_err(|e| IdpError::Internal(format!("vault secret lookup: {e}")))?;
            if vault_secret.is_some() {
                return Ok(vault_secret);
            }
        }
        // Tenant logins never fall back to platform vault or legacy provider secrets.
        if tenant_id.is_some() {
            return Ok(None);
        }
        match self.provider_service.as_ref() {
            Some(service) => service
                .decrypt_provider_secret(provider)
                .map_err(|e| IdpError::Internal(format!("provider secret: {e}"))),
            None if provider.client_secret_ciphertext.is_some() => Err(IdpError::Internal(
                "the provider has a client secret, but the IdP holds no ProviderService".into(),
            )),
            None => Ok(None),
        }
    }

    async fn resolve_request_tenant_id(
        &self,
        req: &SimpleIncomingRequest,
        body_tenant: Option<&str>,
        body_client_id: Option<&str>,
    ) -> Result<Option<String>, IdpError> {
        let query = extract_query(&req.request_url.url);
        let explicit_tenant = body_tenant
            .or_else(|| query_param(&query, "tenant"))
            .or_else(|| query_param(&query, "tenant_id"))
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(String::from)
            .or_else(|| {
                request_header(req, "x-tenant-id")
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
            });

        let policy_svc = self.sign_in_policy_service();
        if let Some(raw_tenant) = explicit_tenant {
            let tenant = policy_svc
                .resolve_tenant_ref(&raw_tenant)
                .await
                .map_err(|e| IdpError::Internal(e.to_string()))?
                .ok_or_else(|| IdpError::NotFound(format!("tenant not found: {raw_tenant}")))?;
            return Ok(Some(tenant.id));
        }

        let client_id = body_client_id
            .or_else(|| query_param(&query, "client_id"))
            .map(str::trim)
            .filter(|s| !s.is_empty());
        if let Some(cid) = client_id {
            return policy_svc
                .find_tenant_id_for_client_app(cid)
                .await
                .map_err(|e| IdpError::Internal(e.to_string()));
        }

        Ok(None)
    }

    async fn enforce_sign_in_method(
        &self,
        tenant_id: Option<&str>,
        method: SignInMethod,
    ) -> Result<Option<HandlerResponse>, IdpError> {
        let enabled = self
            .sign_in_policy_service()
            .is_method_enabled(tenant_id, method)
            .await
            .map_err(|e| IdpError::Internal(e.to_string()))?;
        if enabled {
            Ok(None)
        } else {
            Ok(Some(HandlerResponse::error(
                403,
                "sign_in_method_disabled",
                format!("Sign-in method '{}' is disabled", method.as_str()),
            )))
        }
    }

    async fn enforce_registration_allowed(
        &self,
        tenant_id: Option<&str>,
    ) -> Result<Option<HandlerResponse>, IdpError> {
        let mode = self
            .sign_in_policy_service()
            .effective_registration_mode(tenant_id)
            .await
            .map_err(|e| IdpError::Internal(e.to_string()))?;
        if mode == RegistrationMode::Open {
            Ok(None)
        } else {
            Ok(Some(HandlerResponse::error(
                403,
                "registration_invite_only",
                "Self-registration is disabled; an invitation is required",
            )))
        }
    }

    /// Unified multi-step login: POST /auth/v1/oidc/authorize
    /// Step 1 (email only): check if user exists, return "`password_required`" if no password
    /// Step 2 (email + password): verify credentials, create session or MFA challenge
    ///
    /// # Errors
    ///
    /// Returns [`IdpError`] if the request is not valid or a storage or service call fails.
    pub async fn login(
        &self,
        _ctx: &Ctx,
        req: &SimpleIncomingRequest,
    ) -> Result<HandlerResponse, IdpError> {
        let body = extract_body_text(req.body.as_ref());
        let login_req: LoginRequest = serde_json::from_str(&body)
            .map_err(|e| IdpError::BadRequest(format!("Invalid JSON: {e}")))?;

        let body_tenant = login_req.tenant_id.as_deref().or(login_req.tenant.as_deref());
        let tenant_id = self
            .resolve_request_tenant_id(req, body_tenant, login_req.client_id.as_deref())
            .await?;
        if let Some(denied) = self
            .enforce_sign_in_method(tenant_id.as_deref(), SignInMethod::Password)
            .await?
        {
            return Ok(denied);
        }

        let email = login_req
            .email
            .ok_or_else(|| IdpError::BadRequest("Missing email".into()))?;
        let user = storage::find_user_by_email(self.storage.query_store.as_ref(), &email)
            .await?
            .ok_or_else(|| IdpError::Unauthorized("Invalid credentials".into()))?;

        ensure_user_active(&user, &self.ctx)?;

        // Step 1: email only, no password sent
        let Some(password) = login_req.password else {
            return Ok(HandlerResponse::ok(serde_json::json!({
                "status": "password_required",
                "email": email,
            })));
        };

        // The client and redirect URI are checked before any session or
        // `ToS` code can carry them to the end of the login.
        if login_req.client_id.is_none() && login_req.redirect_uri.is_some() {
            return Err(IdpError::BadRequest(
                "redirect_uri needs a client_id".into(),
            ));
        }
        if let Some(client_id) = login_req.client_id.as_deref() {
            let client = find_client_by_id(self.storage.query_store.as_ref(), client_id)
                .await?
                .ok_or_else(|| IdpError::BadRequest("Unknown client_id".into()))?;
            if let Some(redirect_uri) = login_req.redirect_uri.as_deref() {
                if !client.allows_redirect(redirect_uri) {
                    return Err(IdpError::BadRequest("redirect_uri not allowed".into()));
                }
            }
        }

        // Step 2: verify password
        let valid =
            user_service::verify_password(user.password_hash.as_deref().unwrap_or(""), &password)
                .map_err(|e| IdpError::Internal(e.to_string()))?;

        if !valid {
            // Record failed attempt
            let max = self.config.password_policy.max_failed_attempts;
            let lockout_dur = self.config.password_policy.lockout_duration;
            let mut u = user.clone();
            u.record_failed_attempt(max, lockout_dur, &self.ctx);
            update_user_lockout(
                self.storage.query_store.as_ref(),
                &u.id,
                u.failed_login_attempts,
                u.locked_until,
                &self.ctx,
            )
            .await?;
            let remaining = max.saturating_sub(u.failed_login_attempts);
            return Ok(HandlerResponse::ok(serde_json::json!({
                "status": "invalid_credentials",
                "attempts_remaining": remaining,
            })));
        }

        let pending = PendingLogin {
            auth_method: "password".into(),
            client_id: login_req.client_id,
            redirect_uri: login_req.redirect_uri,
            state: None,
            nonce: None,
        };

        // MFA: a user with a TOTP secret must prove it before the ToS gate
        // and the session.
        if self.mfa_service.has_totp(&user.id).await? {
            let challenge_id = self
                .mfa_service
                .create_challenge(&user.id, pending, self.config.mfa_challenge_ttl)
                .await?;
            return Ok(HandlerResponse::ok(serde_json::json!({
                "status": "mfa_required",
                "challenge_id": challenge_id,
                "type": "totp",
            })));
        }

        self.clear_failed_attempts(&user).await?;
        self.complete_login(&user.id, pending, req).await
    }

    /// Count a failed second-factor attempt toward the account lockout.
    async fn record_failed_attempt(
        &self,
        user: &super::super::models::User,
    ) -> Result<(), IdpError> {
        let mut u = user.clone();
        u.record_failed_attempt(
            self.config.password_policy.max_failed_attempts,
            self.config.password_policy.lockout_duration,
            &self.ctx,
        );
        update_user_lockout(
            self.storage.query_store.as_ref(),
            &u.id,
            u.failed_login_attempts,
            u.locked_until,
            &self.ctx,
        )
        .await?;
        Ok(())
    }

    /// The signed-in user of the request, for the TOTP enrollment routes. A
    /// locked account gets 423: failed codes count toward the lockout.
    async fn enrollment_user(
        &self,
        req: &SimpleIncomingRequest,
    ) -> Result<super::super::models::User, IdpError> {
        let user_id = self
            .authenticated_user(req)
            .await?
            .ok_or_else(|| IdpError::Unauthorized("Authentication required".into()))?;
        let user = storage::find_user_by_id(self.storage.query_store.as_ref(), &user_id)
            .await?
            .ok_or_else(|| IdpError::Unauthorized("Authentication required".into()))?;
        ensure_user_active(&user, &self.ctx)?;
        Ok(user)
    }

    /// A full successful login ends the run of failed attempts: reset the
    /// count and any lockout.
    async fn clear_failed_attempts(
        &self,
        user: &super::super::models::User,
    ) -> Result<(), IdpError> {
        if user.failed_login_attempts > 0 || user.locked_until.is_some() {
            update_user_lockout(
                self.storage.query_store.as_ref(),
                &user.id,
                0,
                None,
                &self.ctx,
            )
            .await?;
        }
        Ok(())
    }

    /// MFA verification: POST /auth/v1/mfa
    ///
    /// The body holds the `challenge_id` from the `mfa_required` login answer
    /// and the one-time `code`. The user comes from the challenge, never from
    /// the body. A challenge allows one attempt; a wrong code counts as a
    /// failed login attempt for the user (account lockout applies).
    ///
    /// # Errors
    ///
    /// Returns [`IdpError`] if the request is not valid or a storage or service call fails.
    pub async fn mfa(
        &self,
        _ctx: &Ctx,
        req: &SimpleIncomingRequest,
    ) -> Result<HandlerResponse, IdpError> {
        let body = extract_body_text(req.body.as_ref());
        let mfa_req: MfaRequest = serde_json::from_str(&body)
            .map_err(|e| IdpError::BadRequest(format!("Invalid JSON: {e}")))?;

        let challenge_id = mfa_req
            .challenge_id
            .ok_or_else(|| IdpError::BadRequest("Missing challenge_id".into()))?;
        let code = mfa_req
            .code
            .ok_or_else(|| IdpError::BadRequest("Missing code".into()))?;

        let invalid = || IdpError::Unauthorized("Invalid or expired MFA challenge or code".into());

        let record = self
            .mfa_service
            .take_challenge(&challenge_id)
            .await?
            .ok_or_else(invalid)?;
        let user = storage::find_user_by_id(self.storage.query_store.as_ref(), &record.user_id)
            .await?
            .ok_or_else(invalid)?;
        ensure_user_active(&user, &self.ctx)?;
        // Checks the code and spends its time step (a code works once).
        if !self.mfa_service.verify_totp_code(&user.id, &code).await? {
            self.record_failed_attempt(&user).await?;
            return Err(invalid());
        }

        self.clear_failed_attempts(&user).await?;
        let mut pending = record.pending_login;
        pending.auth_method = "password+totp".into();
        self.complete_login(&user.id, pending, req).await
    }

    /// Finish a proven authentication. Every path that proves a user (password,
    /// MFA, passkey, WebAuthn, social login) ends here.
    ///
    /// If the user has not accepted the active `ToS` version, no session or
    /// authorization code is made. The answer is
    /// `206 {"status": "tos_required", "tos_await_code", "tos_version"}` and the
    /// client posts the code to `POST /auth/v1/tos/accept`. Otherwise the
    /// session is created (`202` with `Set-Cookie` and `Location`), or, for
    /// social login, the authorization code is made (`302`).
    async fn complete_login(
        &self,
        user_id: &str,
        pending: PendingLogin,
        req: &SimpleIncomingRequest,
    ) -> Result<HandlerResponse, IdpError> {
        if let Some(user) =
            storage::find_user_by_id(self.storage.query_store.as_ref(), user_id).await?
        {
            if user.is_deleted() || user.is_disabled() {
                return Err(IdpError::Unauthorized(
                    "Account is disabled or deleted".into(),
                ));
            }
        } else {
            return Err(IdpError::Unauthorized("Account not found".into()));
        }

        if let Some(challenge) = self
            .tos_service
            .gate(user_id, pending.clone(), self.config.tos_code_ttl)
            .await?
        {
            // A social login ends in a browser redirect: send the browser to
            // the ToS page, with the code in the fragment.
            if pending.auth_method == "social" {
                if let Some(page) = self.config.tos_page_url.as_deref() {
                    return Ok(HandlerResponse::redirect(&format!(
                        "{page}#tos_await_code={}&tos_version={}",
                        urlencoding::encode(&challenge.code),
                        urlencoding::encode(&challenge.tos_version),
                    )));
                }
            }
            return Ok(HandlerResponse {
                status: 206,
                body: serde_json::json!({
                    "status": "tos_required",
                    "tos_await_code": challenge.code,
                    "tos_version": challenge.tos_version,
                }),
                headers: vec![],
            });
        }

        if pending.auth_method == "social" {
            // Intersect default social scopes with the client's allowed scopes.
            let social_scope = if let Some(client_id) = pending.client_id.as_deref() {
                if let Some(client) =
                    find_client_by_id(self.storage.query_store.as_ref(), client_id).await?
                {
                    let allowed: Vec<&str> = ["openid", "profile", "email"]
                        .into_iter()
                        .filter(|s| client.allows_scope(s))
                        .collect();
                    if allowed.is_empty() {
                        "openid".to_string()
                    } else {
                        allowed.join(" ")
                    }
                } else {
                    "openid".to_string()
                }
            } else {
                "openid".to_string()
            };
            // The code is bound to the client that asked for the login; the
            // token endpoint checks it.
            let auth_code = crate::server::models::AuthorizationCode::new(
                user_id.to_string(),
                pending.client_id.clone().unwrap_or_default(),
                pending.redirect_uri.clone().unwrap_or_default(),
                None,
                social_scope,
                pending.nonce.clone(),
                self.config.auth_code_ttl,
                &self.ctx,
            )
            .map_err(|e| IdpError::Internal(e.to_string()))?;
            storage::store_auth_code(self.storage.query_store.as_ref(), &auth_code)
                .await
                .map_err(|e| IdpError::Internal(format!("store auth code: {e}")))?;
            let app_state = pending.state.as_deref().unwrap_or("");
            let redirect_uri = pending.redirect_uri.as_deref().unwrap_or("/");
            let redirect_to = format!("{redirect_uri}?code={}&state={app_state}", auth_code.code);
            return Ok(HandlerResponse::redirect(&redirect_to));
        }

        let user_agent = request_header(req, "user-agent");
        let (_session, cookies) = self
            .session_service
            .create_session(user_id, None, user_agent.as_deref())
            .await
            .map_err(|e| IdpError::Internal(e.to_string()))?;
        let mut headers: Vec<(String, String)> = cookies
            .iter()
            .map(|c| ("Set-Cookie".to_string(), c.to_set_cookie_string()))
            .collect();
        headers.push((
            "Location".to_string(),
            pending.redirect_uri.unwrap_or_else(|| "/".to_string()),
        ));
        Ok(HandlerResponse {
            status: if pending.auth_method == "social_session" {
                302
            } else {
                202
            },
            body: serde_json::json!({ "status": "authenticated", "user_id": user_id }),
            headers,
        })
    }

    /// The user of the request's session cookie or bearer access token, if
    /// either is valid.
    async fn authenticated_user(
        &self,
        req: &SimpleIncomingRequest,
    ) -> Result<Option<String>, IdpError> {
        let cookie_name = self.session_service.token_cookie_name();
        if let Some(token) = request_cookie(req, cookie_name) {
            if let Some(session) = self
                .session_service
                .get_session(&token)
                .await
                .map_err(|e| IdpError::Internal(e.to_string()))?
            {
                return Ok(Some(session.user_id));
            }
        }
        if let Some(header) = request_header(req, "authorization") {
            if let Some(token) = crate::shared::middleware::extract_bearer_token(Some(&header)) {
                if let Ok(claims) = self.token_service.verify_access_token(&token) {
                    if let Some(sub) = claims.get("sub").and_then(|v| v.as_str()) {
                        return Ok(Some(sub.to_string()));
                    }
                }
            }
        }
        Ok(None)
    }

    /// Start TOTP enrollment: POST /auth/v1/mfa/totp/enroll/start
    ///
    /// Needs a session (cookie or bearer). Makes a secret and returns it with
    /// an `otpauth_uri` for an authenticator app. The secret is stored
    /// encrypted and is not active until `enroll/confirm` gets a first code. A
    /// user who already has a TOTP secret must send the `current_code` in the
    /// body, so a stolen session cannot replace the second factor.
    ///
    /// # Errors
    ///
    /// Returns [`IdpError`] if the request is not valid, not authenticated, or a
    /// storage or service call fails.
    pub async fn totp_enroll_start(
        &self,
        _ctx: &Ctx,
        req: &SimpleIncomingRequest,
    ) -> Result<HandlerResponse, IdpError> {
        let user = self.enrollment_user(req).await?;
        let user_id = user.id.clone();
        if self.config.totp_keys.active().is_none() {
            return Err(IdpError::Internal(
                "TOTP enrollment is not configured (no encryption key)".into(),
            ));
        }
        let body = extract_body_text(req.body.as_ref());
        let body: serde_json::Value = if body.trim().is_empty() {
            serde_json::json!({})
        } else {
            serde_json::from_str(&body)
                .map_err(|e| IdpError::BadRequest(format!("Invalid JSON: {e}")))?
        };

        if self.mfa_service.has_totp(&user_id).await? {
            let code = body
                .get("current_code")
                .and_then(|v| v.as_str())
                .ok_or_else(|| {
                    IdpError::Unauthorized("current_code is required to replace the secret".into())
                })?;
            if !self.mfa_service.verify_totp_code(&user_id, code).await? {
                self.record_failed_attempt(&user).await?;
                return Err(IdpError::Unauthorized("Invalid current_code".into()));
            }
        }

        let enrollment = self
            .mfa_service
            .start_enrollment(&user_id, self.config.totp_enrollment_ttl)
            .await?;
        let issuer = self.config.issuer_url.trim_end_matches('/');
        let uri = format!(
            "otpauth://totp/{}:{}?secret={}&issuer={}&algorithm={}&digits=6&period=30",
            urlencoding::encode(issuer),
            urlencoding::encode(&user.email),
            enrollment.secret_base32,
            urlencoding::encode(issuer),
            enrollment.algorithm.uri_name(),
        );
        Ok(HandlerResponse::ok(serde_json::json!({
            "secret": enrollment.secret_base32,
            "otpauth_uri": uri,
            "expires_in": self.config.totp_enrollment_ttl.as_secs(),
        })))
    }

    /// Confirm TOTP enrollment: POST /auth/v1/mfa/totp/enroll/confirm
    ///
    /// Needs a session. The body is `{"code": "..."}`, a first code made from
    /// the secret that `enroll/start` returned. One start allows one attempt.
    ///
    /// # Errors
    ///
    /// Returns [`IdpError`] if the request is not valid, not authenticated, or a
    /// storage or service call fails.
    pub async fn totp_enroll_confirm(
        &self,
        _ctx: &Ctx,
        req: &SimpleIncomingRequest,
    ) -> Result<HandlerResponse, IdpError> {
        let user = self.enrollment_user(req).await?;
        let body = extract_body_text(req.body.as_ref());
        let body: serde_json::Value = serde_json::from_str(&body)
            .map_err(|e| IdpError::BadRequest(format!("Invalid JSON: {e}")))?;
        let code = body
            .get("code")
            .and_then(|v| v.as_str())
            .ok_or_else(|| IdpError::BadRequest("Missing code".into()))?;
        if !self.mfa_service.confirm_enrollment(&user.id, code).await? {
            self.record_failed_attempt(&user).await?;
            return Err(IdpError::Unauthorized(
                "Invalid code or no enrollment in progress".into(),
            ));
        }
        Ok(HandlerResponse::ok(
            serde_json::json!({ "status": "enrolled" }),
        ))
    }

    /// Logout: POST /auth/v1/oidc/logout
    ///
    /// Revokes the session of the session cookie and clears the session
    /// cookies. With no cookie, or one that is not a live session, it still
    /// answers 200 (the client is logged out either way). A bearer access
    /// token is a signed token with no server-side record, so logout cannot
    /// revoke it; it ends when it expires.
    ///
    /// # Errors
    ///
    /// Returns [`IdpError`] if a storage or service call fails.
    pub async fn logout(
        &self,
        _ctx: &Ctx,
        req: &SimpleIncomingRequest,
    ) -> Result<HandlerResponse, IdpError> {
        let cookie_name = self.session_service.token_cookie_name();
        if let Some(token) = request_cookie(req, cookie_name) {
            if let Some(session) = self
                .session_service
                .get_session(&token)
                .await
                .map_err(|e| IdpError::Internal(e.to_string()))?
            {
                self.session_service
                    .revoke_session(&session.id)
                    .await
                    .map_err(|e| IdpError::Internal(e.to_string()))?;
            }
        }
        let headers = self
            .session_service
            .clearing_cookies()
            .iter()
            .map(|c| ("Set-Cookie".to_string(), c.to_set_cookie_string()))
            .collect();
        Ok(HandlerResponse {
            status: 200,
            body: serde_json::json!({ "status": "logged_out" }),
            headers,
        })
    }

    // ─── F03: User Registration ────────────────────────────────────────────────

    /// Register a new user: POST /auth/v1/users/register
    ///
    /// # Errors
    ///
    /// Returns [`IdpError`] if the request is not valid or a storage or service call fails.
    pub async fn register(
        &self,
        ctx: &Ctx,
        req: &SimpleIncomingRequest,
    ) -> Result<HandlerResponse, IdpError> {
        let body = extract_body_text(req.body.as_ref());
        let reg: RegisterRequest = serde_json::from_str(&body)
            .map_err(|e| IdpError::BadRequest(format!("Invalid JSON: {e}")))?;

        let body_tenant = reg.tenant_id.as_deref().or(reg.tenant.as_deref());
        let tenant_id = self
            .resolve_request_tenant_id(req, body_tenant, reg.client_id.as_deref())
            .await?;
        if let Some(denied) = self
            .enforce_registration_allowed(tenant_id.as_deref())
            .await?
        {
            return Ok(denied);
        }

        let email = reg
            .email
            .ok_or_else(|| IdpError::BadRequest("Missing email".into()))?;
        let password = reg
            .password
            .ok_or_else(|| IdpError::BadRequest("Missing password".into()))?;

        // Validate password against policy
        user_service::validate_password(&password, &self.config.password_policy).map_err(
            |errors| {
                IdpError::BadRequest(format!("Password policy violation: {}", errors.join(", ")))
            },
        )?;

        // Check if user already exists
        if storage::find_user_by_email(self.storage.query_store.as_ref(), &email)
            .await?
            .is_some()
        {
            return Err(IdpError::Conflict("user_exists".into()));
        }

        // Hash password
        let hash = user_service::hash_password(&password, ctx)
            .map_err(|e| IdpError::Internal(e.to_string()))?;

        // Create user
        let id = ctx
            .require_env()
            .map_err(|e| IdpError::Internal(e.to_string()))?
            .ids()
            .next_id()
            .to_string();
        let now = now_millis(&self.ctx);
        let user = super::super::models::User {
            id: id.clone(),
            email,
            username: reg.preferred_username,
            password_hash: Some(hash),
            email_verified: false,
            email_verified_at: None,
            created_at: now,
            updated_at: now,
            metadata: reg.user_values,
            failed_login_attempts: 0,
            locked_until: None,
            deleted_at: None,
        };

        storage::create_user(self.storage.query_store.as_ref(), &user, &self.ctx).await?;

        Ok(HandlerResponse::ok(serde_json::json!({
            "id": id,
            "email": user.email,
            "status": "created",
        })))
    }

    /// Dev-mode registration: `POST /auth/v1/dev/register`.
    /// Simplified — no `PoW` required.
    ///
    /// # Errors
    ///
    /// Returns [`IdpError::NotFound`] (404) if [`IdpConfig::dev_mode`] is off.
    /// Otherwise returns [`IdpError`] if the request is not valid or a storage
    /// or service call fails.
    pub async fn dev_register(
        &self,
        ctx: &Ctx,
        req: &SimpleIncomingRequest,
    ) -> Result<HandlerResponse, IdpError> {
        if !self.config.dev_mode {
            return Err(IdpError::NotFound("not found".into()));
        }
        self.register(ctx, req).await
    }

    // ─── F04: Password Reset ────────────────────────────────────────────────────

    /// Request password reset: POST `/auth/v1/users/request_reset`.
    ///
    /// Generates a cryptographically random reset code using the injected
    /// context entropy, stores only its SHA-256 hash in the cache with
    /// `IdpConfig::password_reset_ttl`, and always returns `202` to avoid
    /// email enumeration. Returns `reset_code` in the response body only when
    /// `IdpConfig::dev_mode` is enabled.
    ///
    /// # Errors
    ///
    /// Returns [`IdpError`] if the request is not valid or a storage or service call fails.
    #[tracing::instrument(skip_all)]
    pub async fn request_password_reset(
        &self,
        ctx: &Ctx,
        req: &SimpleIncomingRequest,
    ) -> Result<HandlerResponse, IdpError> {
        use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
        let body = extract_body_text(req.body.as_ref());
        let reset_req: PasswordResetRequest = serde_json::from_str(&body)
            .map_err(|e| IdpError::BadRequest(format!("Invalid JSON: {e}")))?;

        let email = reset_req
            .email
            .ok_or_else(|| IdpError::BadRequest("Missing email".into()))?;

        let env = ctx
            .require_env()
            .map_err(|e| IdpError::Internal(e.to_string()))?;
        let mut raw = [0u8; 32];
        env.entropy()
            .fill(&mut raw)
            .map_err(|e| IdpError::Internal(e.to_string()))?;
        let reset_code = URL_SAFE_NO_PAD.encode(raw);

        // Always return 202 whether or not the user exists (prevents email
        // enumeration); a storage or email delivery failure is still an error.
        if let Some(user) =
            storage::find_user_by_email(self.storage.query_store.as_ref(), &email).await?
        {
            if !user.is_deleted() && !user.is_disabled() {
                let key = password_reset_key(&reset_code);
                let ttl_ms =
                    i64::try_from(self.config.password_reset_ttl.as_millis()).unwrap_or(i64::MAX);
                let record = PasswordResetRecord {
                    user_id: user.id.clone(),
                    expires_at: now_millis(&self.ctx).saturating_add(ttl_ms),
                };
                self.storage
                    .cache
                    .set(&key, record)
                    .await
                    .map_err(|e| IdpError::Internal(format!("cache set: {e}")))?;
                debug!("stored hashed password reset token");

                if let Some(sender) = self.email_sender.as_ref() {
                    let base = self.config.effective_magic_link_base_url();
                    let reset_url = format!(
                        "{base}/auth/v1/users/{}/reset?code={}",
                        urlencoding::encode(&user.id),
                        urlencoding::encode(&reset_code)
                    );
                    let ttl_minutes = self.config.password_reset_ttl.as_secs().div_ceil(60);
                    let message = EmailMessage::new(
                        EmailAddress::new(self.config.effective_email_from()),
                        [EmailAddress::new(user.email.clone())],
                        "Password reset instructions",
                    )
                    .with_text(format!(
                        "Use this reset code to set a new password (valid for {ttl_minutes} minutes):\n\n\
                         Code: {reset_code}\nLink: {reset_url}\n"
                    ))
                    .with_html(format!(
                        "<p>Use this reset code to set a new password (valid for {ttl_minutes} minutes):</p>\
                         <p>Code: <strong>{reset_code}</strong></p>\
                         <p><a href=\"{reset_url}\">Reset password</a></p>"
                    ));
                    sender.send(&message, ctx).await.map_err(|e| {
                        warn!(error = %e, "password reset email delivery failed");
                        IdpError::ServiceUnavailable(format!("email delivery failed: {e}"))
                    })?;
                    info!(user_id = %user.id, "sent password reset email");
                }
            }
        }

        let mut payload = serde_json::json!({
            "status": "reset_requested",
            "message": "If the email exists, a reset link has been sent.",
        });
        if self.config.dev_mode {
            payload["reset_code"] = serde_json::Value::String(reset_code);
        }
        Ok(HandlerResponse::accepted(payload))
    }

    /// Set new password: PUT `/auth/v1/users/{id}/reset`.
    ///
    /// Atomically consumes the hashed reset token from the shared cache, checks
    /// expiry and user binding, updates the password hash in primary storage,
    /// and revokes all existing sessions for the user.
    ///
    /// # Errors
    ///
    /// Returns [`IdpError`] if the request, reset code, password policy, or
    /// storage operation fails.
    #[tracing::instrument(skip_all)]
    pub async fn set_password(
        &self,
        ctx: &Ctx,
        req: &SimpleIncomingRequest,
    ) -> Result<HandlerResponse, IdpError> {
        let user_id = extract_path_param(&req.request_url.url, "/auth/v1/users/")
            .ok_or_else(|| IdpError::BadRequest("Missing user ID".into()))?;
        let body = extract_body_text(req.body.as_ref());
        let set_req: PasswordSetRequest = serde_json::from_str(&body)
            .map_err(|e| IdpError::BadRequest(format!("Invalid JSON: {e}")))?;

        let password = set_req
            .password
            .ok_or_else(|| IdpError::BadRequest("Missing password".into()))?;
        let code = set_req
            .code
            .ok_or_else(|| IdpError::BadRequest("Missing reset code".into()))?;

        // Validate password against policy before spending the reset token.
        user_service::validate_password(&password, &self.config.password_policy).map_err(
            |errors| {
                IdpError::BadRequest(format!("Password policy violation: {}", errors.join(", ")))
            },
        )?;

        let key = password_reset_key(&code);
        let record = self
            .storage
            .cache
            .take::<PasswordResetRecord>(&key)
            .await
            .map_err(|e| IdpError::Internal(format!("cache take: {e}")))?
            .ok_or_else(|| IdpError::Unauthorized("Invalid or expired reset code".into()))?;

        if now_millis(&self.ctx) >= record.expires_at || record.user_id != user_id {
            return Err(IdpError::Unauthorized(
                "Invalid or expired reset code".into(),
            ));
        }

        let hash = user_service::hash_password(&password, ctx)
            .map_err(|e| IdpError::Internal(e.to_string()))?;
        storage::update_user_password(
            self.storage.query_store.as_ref(),
            &user_id,
            &hash,
            &self.ctx,
        )
        .await
        .map_err(|e| IdpError::Internal(e.to_string()))?;
        let revoked_sessions = self
            .session_service
            .revoke_all_sessions(&user_id)
            .await
            .map_err(|e| IdpError::Internal(e.to_string()))?;
        info!(user_id = %user_id, revoked_sessions, "password reset completed");

        Ok(HandlerResponse::ok(serde_json::json!({
            "status": "password_updated",
            "revoked_sessions": revoked_sessions,
        })))
    }

    // ─── F05: Proof of Work ────────────────────────────────────────────────────

    /// Get `PoW` challenge: GET /auth/v1/pow
    ///
    /// # Errors
    ///
    /// Returns [`IdpError`] if the request is not valid or a storage or service call fails.
    pub async fn pow_challenge(
        &self,
        _ctx: &Ctx,
        _req: &SimpleIncomingRequest,
    ) -> Result<HandlerResponse, IdpError> {
        let challenge = self
            .pow_service
            .generate_challenge()
            .await
            .map_err(|e| IdpError::Internal(e.to_string()))?;
        let body =
            serde_json::to_value(&challenge).map_err(|e| IdpError::Internal(e.to_string()))?;
        Ok(HandlerResponse::ok(body))
    }

    /// Solve `PoW` challenge: POST /auth/v1/pow
    ///
    /// # Errors
    ///
    /// Returns [`IdpError`] if the request is not valid or a storage or service call fails.
    pub async fn pow_solve(
        &self,
        _ctx: &Ctx,
        req: &SimpleIncomingRequest,
    ) -> Result<HandlerResponse, IdpError> {
        let body = extract_body_text(req.body.as_ref());
        let solution: PowSolution = serde_json::from_str(&body)
            .map_err(|e| IdpError::BadRequest(format!("Invalid JSON: {e}")))?;

        if self.pow_service.verify_solution(&solution).await {
            Ok(HandlerResponse::ok(serde_json::json!({
                "valid": true,
            })))
        } else {
            Ok(HandlerResponse::ok(serde_json::json!({
                "error": "invalid_pow",
            })))
        }
    }

    // ─── F08: Template/Config API ──────────────────────────────────────────────

    /// Get template config: GET /auth/v1/templates/config
    ///
    /// # Errors
    ///
    /// Returns [`IdpError`] if the request is not valid or a storage or service call fails.
    pub fn template_config(
        &self,
        _ctx: &Ctx,
        _req: &SimpleIncomingRequest,
    ) -> Result<HandlerResponse, IdpError> {
        Ok(HandlerResponse::ok(serde_json::json!({
            "password_policy": {
                "min_length": self.config.password_policy.min_length,
                "require_uppercase": self.config.password_policy.require_uppercase,
                "require_lowercase": self.config.password_policy.require_lowercase,
                "require_number": self.config.password_policy.require_number,
                "require_special": self.config.password_policy.require_special,
            },
            "issuer": self.config.issuer_url,
        })))
    }

    /// Get password policy: GET `/auth/v1/templates/password_policy`
    ///
    /// # Errors
    ///
    /// Returns [`IdpError`] if the request is not valid or a storage or service call fails.
    pub fn password_policy(
        &self,
        _ctx: &Ctx,
        _req: &SimpleIncomingRequest,
    ) -> Result<HandlerResponse, IdpError> {
        Ok(HandlerResponse::ok(serde_json::json!({
            "min_length": self.config.password_policy.min_length,
            "require_uppercase": self.config.password_policy.require_uppercase,
            "require_lowercase": self.config.password_policy.require_lowercase,
            "require_number": self.config.password_policy.require_number,
            "require_special": self.config.password_policy.require_special,
        })))
    }

    // ─── F09: Account Management ───────────────────────────────────────────────

    /// Get user info: GET /auth/v1/users/{id}
    ///
    /// # Errors
    ///
    /// Returns [`IdpError`] if the request is not valid or a storage or service call fails.
    pub async fn get_user(
        &self,
        _ctx: &Ctx,
        req: &SimpleIncomingRequest,
    ) -> Result<HandlerResponse, IdpError> {
        let user_id = extract_path_param(&req.request_url.url, "/auth/v1/users/")
            .ok_or_else(|| IdpError::BadRequest("Missing user ID".into()))?;

        let user = storage::find_user_by_id(self.storage.query_store.as_ref(), &user_id)
            .await
            .map_err(|e| IdpError::Internal(e.to_string()))?
            .ok_or_else(|| IdpError::NotFound("User not found".into()))?;

        Ok(HandlerResponse::ok(serde_json::json!({
            "id": user.id,
            "email": user.email,
            "username": user.username,
            "email_verified": user.email_verified,
            "created_at": user.created_at,
            "updated_at": user.updated_at,
        })))
    }

    /// Update user info: PUT /auth/v1/users/{id}
    ///
    /// # Errors
    ///
    /// Returns [`IdpError`] if the request is not valid or a storage or service call fails.
    #[tracing::instrument(skip_all)]
    pub async fn update_user(
        &self,
        _ctx: &Ctx,
        req: &SimpleIncomingRequest,
    ) -> Result<HandlerResponse, IdpError> {
        let user_id = extract_path_param(&req.request_url.url, "/auth/v1/users/")
            .ok_or_else(|| IdpError::BadRequest("Missing user ID".into()))?;

        let existing = storage::find_user_by_id(self.storage.query_store.as_ref(), &user_id)
            .await
            .map_err(|e| IdpError::Internal(e.to_string()))?
            .ok_or_else(|| IdpError::NotFound("User not found".into()))?;

        let body = extract_body_text(req.body.as_ref());
        let update: serde_json::Value = serde_json::from_str(&body)
            .map_err(|e| IdpError::BadRequest(format!("Invalid JSON: {e}")))?;

        let username = update.get("username").and_then(|v| v.as_str());
        storage::update_user_profile(
            self.storage.query_store.as_ref(),
            &user_id,
            username,
            &self.ctx,
        )
        .await
        .map_err(|e| IdpError::Internal(e.to_string()))?;

        if existing.username.as_deref() != username {
            if let Err(err) = self
                .security_events
                .emit_identifier_changed(&user_id, username.map(String::from))
                .await
            {
                warn!(error = %err, user_id = %user_id, "failed to emit identifier-changed event");
            }
        }

        Ok(HandlerResponse::ok(serde_json::json!({
            "status": "updated",
            "username": username,
        })))
    }

    /// Change password: POST `/auth/v1/users/{id}/change_password`
    ///
    /// # Errors
    ///
    /// Returns [`IdpError`] if the request is not valid or a storage or service call fails.
    pub async fn change_password(
        &self,
        ctx: &Ctx,
        req: &SimpleIncomingRequest,
    ) -> Result<HandlerResponse, IdpError> {
        let user_id = extract_path_param(&req.request_url.url, "/auth/v1/users/")
            .ok_or_else(|| IdpError::BadRequest("Missing user ID".into()))?;

        let body = extract_body_text(req.body.as_ref());
        let req_body: ChangePasswordRequest = serde_json::from_str(&body)
            .map_err(|e| IdpError::BadRequest(format!("Invalid JSON: {e}")))?;

        let current = req_body
            .current_password
            .ok_or_else(|| IdpError::BadRequest("Missing current_password".into()))?;
        let new_pw = req_body
            .new_password
            .ok_or_else(|| IdpError::BadRequest("Missing new_password".into()))?;

        // Fetch user to verify current password
        let user = storage::find_user_by_id(self.storage.query_store.as_ref(), &user_id)
            .await
            .map_err(|e| IdpError::Internal(e.to_string()))?
            .ok_or_else(|| IdpError::NotFound("User not found".into()))?;

        let current_hash = user
            .password_hash
            .ok_or_else(|| IdpError::BadRequest("User has no password set".into()))?;

        // Verify current password
        let valid = user_service::verify_password(&current_hash, &current)
            .map_err(|e| IdpError::Internal(e.to_string()))?;
        if !valid {
            return Err(IdpError::BadRequest("Current password is incorrect".into()));
        }

        // Validate new password
        user_service::validate_password(&new_pw, &self.config.password_policy).map_err(
            |errors| {
                IdpError::BadRequest(format!("Password policy violation: {}", errors.join(", ")))
            },
        )?;

        // Hash and store new password
        let new_hash = user_service::hash_password(&new_pw, ctx)
            .map_err(|e| IdpError::Internal(e.to_string()))?;

        storage::update_user_password(
            self.storage.query_store.as_ref(),
            &user_id,
            &new_hash,
            &self.ctx,
        )
        .await
        .map_err(|e| IdpError::Internal(e.to_string()))?;

        Ok(HandlerResponse::ok(serde_json::json!({
            "status": "password_changed",
        })))
    }

    /// List user sessions: GET `/auth/v1/users/{id}/sessions`.
    ///
    /// Returns metadata for active sessions without exposing raw session tokens.
    ///
    /// # Errors
    ///
    /// Returns [`IdpError`] if the request is not valid or a storage or service call fails.
    #[tracing::instrument(skip_all)]
    pub async fn list_sessions(
        &self,
        _ctx: &Ctx,
        req: &SimpleIncomingRequest,
    ) -> Result<HandlerResponse, IdpError> {
        let user_id = extract_path_param(&req.request_url.url, "/auth/v1/users/")
            .ok_or_else(|| IdpError::BadRequest("Missing user ID".into()))?;

        let sessions = self
            .session_service
            .list_sessions(&user_id)
            .await
            .map_err(|e| IdpError::Internal(e.to_string()))?;
        let entries: Vec<serde_json::Value> = sessions
            .into_iter()
            .map(|session| {
                serde_json::json!({
                    "id": session.id,
                    "created_at": session.created_at.timestamp_millis(),
                    "expires_at": session.expires_at.timestamp_millis(),
                    "last_activity": session.last_active_at.timestamp_millis(),
                    "ip_address": session.ip_address,
                    "user_agent": session.user_agent,
                })
            })
            .collect();
        Ok(HandlerResponse::ok(serde_json::json!({
            "sessions": entries,
        })))
    }

    /// Revoke account: POST `/auth/v1/users/{id}/revoke`.
    ///
    /// Blocks revoking bootstrap administrator accounts and the last active
    /// administrator account. Soft-deletes the user, revokes all active
    /// sessions, and emits an `account-disabled` Security Event Token.
    ///
    /// # Errors
    ///
    /// Returns [`IdpError`] if the request is refused or a storage call fails.
    #[tracing::instrument(skip_all)]
    pub async fn revoke_user(
        &self,
        _ctx: &Ctx,
        req: &SimpleIncomingRequest,
    ) -> Result<HandlerResponse, IdpError> {
        let user_id = extract_path_param(&req.request_url.url, "/auth/v1/users/")
            .ok_or_else(|| IdpError::BadRequest("Missing user ID".into()))?;

        let target = storage::find_user_by_id(self.storage.query_store.as_ref(), &user_id)
            .await
            .map_err(|e| IdpError::Internal(e.to_string()))?
            .ok_or_else(|| IdpError::NotFound("User not found".into()))?;

        if self.config.is_bootstrap_admin(&target.email) {
            return Err(IdpError::Conflict(
                "Cannot revoke a bootstrap admin account".into(),
            ));
        }
        if target.is_admin(&self.config) {
            let active_admins = storage::count_active_admins(
                self.storage.query_store.as_ref(),
                &self.config,
                &self.ctx,
            )
            .await
            .map_err(|e| IdpError::Internal(e.to_string()))?;
            if active_admins <= 1 {
                return Err(IdpError::Conflict(
                    "Cannot revoke the last active admin account".into(),
                ));
            }
        }

        storage::soft_delete_user(self.storage.query_store.as_ref(), &user_id, &self.ctx)
            .await
            .map_err(|e| IdpError::Internal(e.to_string()))?;
        let revoked_sessions = self
            .session_service
            .revoke_all_sessions(&user_id)
            .await
            .map_err(|e| IdpError::Internal(e.to_string()))?;

        if let Err(err) = self.security_events.emit_account_disabled(&user_id).await {
            warn!(error = %err, user_id = %user_id, "failed to emit account-disabled event");
        }
        info!(user_id = %user_id, revoked_sessions, "revoked user account");

        Ok(HandlerResponse::ok(serde_json::json!({
            "status": "account_revoked",
            "revoked_sessions": revoked_sessions,
        })))
    }

    // ─── F06: WebAuthn/FIDO2 ───────────────────────────────────────────────────

    /// WebAuthn register start: POST /auth/v1/webauthn/register/start
    ///
    /// # Errors
    ///
    /// Returns [`IdpError`] if the request is not valid or a storage or service call fails.
    pub async fn webauthn_register_start(
        &self,
        _ctx: &Ctx,
        req: &SimpleIncomingRequest,
    ) -> Result<HandlerResponse, IdpError> {
        let body = extract_body_text(req.body.as_ref());
        let start_req: serde_json::Value = serde_json::from_str(&body)
            .map_err(|e| IdpError::BadRequest(format!("Invalid JSON: {e}")))?;
        let user_id = start_req
            .get("user_id")
            .and_then(|v| v.as_str())
            .ok_or_else(|| IdpError::BadRequest("Missing user_id".into()))?;
        let email = start_req
            .get("email")
            .and_then(|v| v.as_str())
            .ok_or_else(|| IdpError::BadRequest("Missing email".into()))?;

        let options = self
            .webauthn_service
            .register_start(user_id, email)
            .await
            .map_err(|e| IdpError::Internal(e.to_string()))?;
        let body = serde_json::to_value(&options).map_err(|e| IdpError::Internal(e.to_string()))?;
        Ok(HandlerResponse::ok(body))
    }

    /// WebAuthn register finish: POST /auth/v1/webauthn/register/finish
    ///
    /// # Errors
    ///
    /// Returns [`IdpError`] if the request is not valid or a storage or service call fails.
    pub async fn webauthn_register_finish(
        &self,
        _ctx: &Ctx,
        req: &SimpleIncomingRequest,
    ) -> Result<HandlerResponse, IdpError> {
        let body = extract_body_text(req.body.as_ref());
        let finish_req: WebAuthnRegisterFinishRequest = serde_json::from_str(&body)
            .map_err(|e| IdpError::BadRequest(format!("Invalid JSON: {e}")))?;

        let passkey = self
            .webauthn_service
            .register_finish(&finish_req)
            .await
            .map_err(|e| IdpError::Internal(e.to_string()))?;
        Ok(HandlerResponse::ok(serde_json::json!({
            "id": passkey.id,
            "name": passkey.name,
        })))
    }

    /// WebAuthn auth start: POST /auth/v1/webauthn/login/start
    ///
    /// # Errors
    ///
    /// Returns [`IdpError`] if the request is not valid or a storage or service call fails.
    pub async fn webauthn_auth_start(
        &self,
        _ctx: &Ctx,
        req: &SimpleIncomingRequest,
    ) -> Result<HandlerResponse, IdpError> {
        let body = extract_body_text(req.body.as_ref());
        let start_req: serde_json::Value = serde_json::from_str(&body)
            .map_err(|e| IdpError::BadRequest(format!("Invalid JSON: {e}")))?;
        let tenant_id = self
            .resolve_request_tenant_id(
                req,
                json_tenant_field(&start_req),
                start_req.get("client_id").and_then(|v| v.as_str()),
            )
            .await?;
        if let Some(denied) = self
            .enforce_sign_in_method(tenant_id.as_deref(), SignInMethod::Passkey)
            .await?
        {
            return Ok(denied);
        }
        let user_id = start_req
            .get("user_id")
            .and_then(|v| v.as_str())
            .ok_or_else(|| IdpError::BadRequest("Missing user_id".into()))?;

        let options = self
            .webauthn_service
            .auth_start(user_id)
            .await
            .map_err(|e| IdpError::Internal(e.to_string()))?;
        let body = serde_json::to_value(&options).map_err(|e| IdpError::Internal(e.to_string()))?;
        Ok(HandlerResponse::ok(body))
    }

    /// WebAuthn auth finish: POST /auth/v1/webauthn/login/finish
    ///
    /// # Errors
    ///
    /// Returns [`IdpError`] if the request is not valid or a storage or service call fails.
    pub async fn webauthn_auth_finish(
        &self,
        _ctx: &Ctx,
        req: &SimpleIncomingRequest,
    ) -> Result<HandlerResponse, IdpError> {
        let body = extract_body_text(req.body.as_ref());
        let tenant_id = self
            .resolve_request_tenant_id(req, None, None)
            .await?;
        if let Some(denied) = self
            .enforce_sign_in_method(tenant_id.as_deref(), SignInMethod::Passkey)
            .await?
        {
            return Ok(denied);
        }
        let finish_req: WebAuthnAuthFinishRequest = serde_json::from_str(&body)
            .map_err(|e| IdpError::BadRequest(format!("Invalid JSON: {e}")))?;

        let user_id = self
            .webauthn_service
            .auth_finish(&finish_req)
            .await
            .map_err(|e| IdpError::Internal(e.to_string()))?;
        self.complete_login(&user_id, passkey_pending("webauthn"), req)
            .await
    }

    /// Passkey-only login start: POST /auth/v1/passkey/login/start
    ///
    /// # Errors
    ///
    /// Returns [`IdpError`] if the request is not valid or a storage or service call fails.
    pub async fn passkey_login_start(
        &self,
        _ctx: &Ctx,
        req: &SimpleIncomingRequest,
    ) -> Result<HandlerResponse, IdpError> {
        let body = extract_body_text(req.body.as_ref());
        let tenant_id = self
            .resolve_request_tenant_id(req, None, None)
            .await?;
        if let Some(denied) = self
            .enforce_sign_in_method(tenant_id.as_deref(), SignInMethod::Passkey)
            .await?
        {
            return Ok(denied);
        }
        let start_req: PasskeyLoginStartRequest = serde_json::from_str(&body)
            .map_err(|e| IdpError::BadRequest(format!("Invalid JSON: {e}")))?;
        let email = start_req
            .email
            .ok_or_else(|| IdpError::BadRequest("Missing email".into()))?;

        let options = self
            .webauthn_service
            .passkey_login_start(&email)
            .await
            .map_err(|e| IdpError::Internal(e.to_string()))?;
        let body = serde_json::to_value(&options).map_err(|e| IdpError::Internal(e.to_string()))?;
        Ok(HandlerResponse::ok(body))
    }

    /// Passkey-only login finish: POST /auth/v1/passkey/login/finish
    ///
    /// # Errors
    ///
    /// Returns [`IdpError`] if the request is not valid or a storage or service call fails.
    pub async fn passkey_login_finish(
        &self,
        _ctx: &Ctx,
        req: &SimpleIncomingRequest,
    ) -> Result<HandlerResponse, IdpError> {
        let body = extract_body_text(req.body.as_ref());
        let tenant_id = self
            .resolve_request_tenant_id(req, None, None)
            .await?;
        if let Some(denied) = self
            .enforce_sign_in_method(tenant_id.as_deref(), SignInMethod::Passkey)
            .await?
        {
            return Ok(denied);
        }
        let finish_req: PasskeyLoginFinishRequest = serde_json::from_str(&body)
            .map_err(|e| IdpError::BadRequest(format!("Invalid JSON: {e}")))?;

        let user_id = self
            .webauthn_service
            .passkey_login_finish(&finish_req)
            .await
            .map_err(|e| IdpError::Internal(e.to_string()))?;
        self.complete_login(&user_id, passkey_pending("passkey"), req)
            .await
    }

    /// Delete passkey: DELETE /auth/v1/webauthn/{id}
    ///
    /// # Errors
    ///
    /// Returns [`IdpError`] if the request is not valid or a storage or service call fails.
    pub async fn delete_passkey(
        &self,
        _ctx: &Ctx,
        req: &SimpleIncomingRequest,
    ) -> Result<HandlerResponse, IdpError> {
        let passkey_id = extract_path_param(&req.request_url.url, "/auth/v1/webauthn/")
            .ok_or_else(|| IdpError::BadRequest("Missing passkey ID".into()))?;

        self.webauthn_service
            .delete_passkey(&passkey_id)
            .await
            .map_err(|e| IdpError::Internal(e.to_string()))?;
        Ok(HandlerResponse::ok(
            serde_json::json!({ "status": "deleted" }),
        ))
    }

    /// Rename passkey: PUT /auth/v1/webauthn/{id}
    ///
    /// # Errors
    ///
    /// Returns [`IdpError`] if the request is not valid or a storage or service call fails.
    pub async fn rename_passkey(
        &self,
        _ctx: &Ctx,
        req: &SimpleIncomingRequest,
    ) -> Result<HandlerResponse, IdpError> {
        let passkey_id = extract_path_param(&req.request_url.url, "/auth/v1/webauthn/")
            .ok_or_else(|| IdpError::BadRequest("Missing passkey ID".into()))?;

        let body = extract_body_text(req.body.as_ref());
        let rename_req: serde_json::Value = serde_json::from_str(&body)
            .map_err(|e| IdpError::BadRequest(format!("Invalid JSON: {e}")))?;
        let name = rename_req
            .get("name")
            .and_then(|v| v.as_str())
            .ok_or_else(|| IdpError::BadRequest("Missing name".into()))?;

        self.webauthn_service
            .rename_passkey(&passkey_id, name)
            .await
            .map_err(|e| IdpError::Internal(e.to_string()))?;
        Ok(HandlerResponse::ok(
            serde_json::json!({ "status": "renamed" }),
        ))
    }

    // ─── F07: Terms of Service ─────────────────────────────────────────────────

    /// Get latest `ToS`: GET /auth/v1/tos/latest
    ///
    /// # Errors
    ///
    /// Returns [`IdpError`] if the request is not valid or a storage or service call fails.
    pub async fn tos_latest(
        &self,
        _ctx: &Ctx,
        _req: &SimpleIncomingRequest,
    ) -> Result<HandlerResponse, IdpError> {
        match self.tos_service.get_latest().await? {
            Some(tos) => Ok(HandlerResponse::ok(serde_json::json!({
                "version": tos.version,
                "content": tos.content,
                "effective_from": tos.effective_from,
            }))),
            None => Ok(HandlerResponse::ok(serde_json::json!({
                "version": null,
                "message": "No ToS configured.",
            }))),
        }
    }

    /// Accept `ToS`: POST /auth/v1/tos/accept
    ///
    /// Two modes:
    ///
    /// - `{"tos_await_code": "...", "tos_version": "..."}`: the code from a
    ///   `206 tos_required` login answer. The acceptance is recorded for the
    ///   user the code was issued to, then the pending login is finished (the
    ///   same answer as a normal login: `202` with `Set-Cookie` and `Location`).
    /// - `{"tos_version": "..."}` with a valid session cookie or bearer access
    ///   token: the acceptance is recorded for the session's user.
    ///
    /// A `user_id` in the body is ignored in both modes. With neither a code
    /// nor a session the answer is 401.
    ///
    /// Errors: an unknown, used or expired code gives 401 `invalid_tos_code`
    /// (one answer for all three). A version that is not the code's version or
    /// not the active version gives 409 `tos_version_mismatch` with the active
    /// version.
    ///
    /// # Errors
    ///
    /// Returns [`IdpError`] if the request is not valid or a storage or service call fails.
    pub async fn tos_accept(
        &self,
        _ctx: &Ctx,
        req: &SimpleIncomingRequest,
    ) -> Result<HandlerResponse, IdpError> {
        let body = extract_body_text(req.body.as_ref());
        let accept_req: serde_json::Value = serde_json::from_str(&body)
            .map_err(|e| IdpError::BadRequest(format!("Invalid JSON: {e}")))?;
        // `user_id` in the body is deliberately never read.
        let version = accept_req.get("tos_version").and_then(|v| v.as_str());
        let code = accept_req.get("tos_await_code").and_then(|v| v.as_str());

        if let Some(code) = code {
            let version =
                version.ok_or_else(|| IdpError::BadRequest("Missing tos_version".into()))?;
            // Deleted by `take_code` before anything else happens.
            let Some(record) = self.tos_service.take_code(code).await? else {
                return Ok(HandlerResponse {
                    status: 401,
                    body: serde_json::json!({
                        "error": "invalid_tos_code",
                        "error_description": "The ToS code is not valid.",
                    }),
                    headers: vec![],
                });
            };
            if record.tos_version != version {
                return self.tos_version_mismatch().await;
            }
            match self
                .tos_service
                .accept_version(&record.user_id, &record.tos_version, None)
                .await
            {
                Ok(()) => {}
                Err(TosAcceptError::VersionMismatch { .. } | TosAcceptError::NoActiveVersion) => {
                    return self.tos_version_mismatch().await;
                }
                Err(TosAcceptError::Storage(e)) => return Err(e.into()),
            }
            return self
                .complete_login(&record.user_id, record.pending_login, req)
                .await;
        }

        let user_id = self
            .authenticated_user(req)
            .await?
            .ok_or_else(|| IdpError::Unauthorized("Authentication required".into()))?;
        let version = version.ok_or_else(|| IdpError::BadRequest("Missing tos_version".into()))?;
        match self
            .tos_service
            .accept_version(&user_id, version, None)
            .await
        {
            Ok(()) => Ok(HandlerResponse::ok(serde_json::json!({
                "status": "accepted",
                "tos_version": version,
            }))),
            Err(TosAcceptError::VersionMismatch { .. } | TosAcceptError::NoActiveVersion) => {
                self.tos_version_mismatch().await
            }
            Err(TosAcceptError::Storage(e)) => Err(e.into()),
        }
    }

    /// The 409 answer for a wrong or stale `ToS` version; it names the active
    /// version.
    async fn tos_version_mismatch(&self) -> Result<HandlerResponse, IdpError> {
        let active = self.tos_service.get_latest().await?.map(|v| v.version);
        Ok(HandlerResponse {
            status: 409,
            body: serde_json::json!({
                "error": "tos_version_mismatch",
                "error_description": "The ToS version is not the active version.",
                "active_version": active,
            }),
            headers: vec![],
        })
    }

    // ── F011 Social login handlers ────────────────────────────────────────

    /// The absolute callback URL registered with the upstream provider.
    ///
    /// Both the authorize request and the token form must carry this exact
    /// value, so both handlers call this helper. It reads the issuer and the
    /// route prefix the server was built with, so it is deterministic.
    fn upstream_callback_url(&self, provider_id: &str) -> String {
        let origin = self.config.issuer_url.trim_end_matches('/');
        let prefix = self.route_prefix.trim_end_matches('/');
        let id = urlencoding::encode(provider_id);
        format!("{origin}{prefix}/callback?provider={id}")
    }

    /// Direct first-party social login callback URL (`/auth/v1/social/{id}/callback`).
    fn direct_social_callback_url(&self, provider_id: &str) -> String {
        let origin = self.config.issuer_url.trim_end_matches('/');
        let id = urlencoding::encode(provider_id);
        format!("{origin}/auth/v1/social/{id}/callback")
    }

    /// List enabled social login providers: `GET /auth/v1/social/providers`.
    ///
    /// Returns only active providers with `id`, `name`, and `authorize_url_path`.
    /// Never exposes client secrets or internal credentials.
    ///
    /// # Errors
    ///
    /// Returns [`IdpError::Internal`] if reading providers from storage fails.
    #[tracing::instrument(skip_all)]
    pub async fn social_providers(
        &self,
        _ctx: &Ctx,
        req: &SimpleIncomingRequest,
    ) -> Result<HandlerResponse, IdpError> {
        if !self.social_login_enabled {
            return Ok(HandlerResponse::ok(serde_json::json!({ "providers": [] })));
        }
        let tenant_id = self.resolve_request_tenant_id(req, None, None).await?;
        let policy_svc = self.sign_in_policy_service();
        let mut raw_providers = Vec::new();
        let mut seen_ids = std::collections::BTreeSet::new();

        if let Some(tid) = tenant_id.as_deref() {
            let mut t_stream = self
                .storage
                .query_store
                .query(
                    "SELECT provider_id, name, is_active FROM tenant_upstream_providers \
                     WHERE tenant_id = ? ORDER BY provider_id ASC",
                    &[DataValue::Text(tid.to_string())],
                )
                .await
                .map_err(|e| IdpError::Internal(format!("tenant provider list: {e}")))?;
            while let Some(item) = t_stream.next().await {
                let row =
                    item.map_err(|e| IdpError::Internal(format!("tenant provider row: {e}")))?;
                let id: String = row
                    .get_by_name("provider_id")
                    .map_err(|e| IdpError::Internal(format!("provider id: {e}")))?;
                let name: String = row
                    .get_by_name("name")
                    .map_err(|e| IdpError::Internal(format!("provider name: {e}")))?;
                let is_active: i64 = row
                    .get_by_name("is_active")
                    .map_err(|e| IdpError::Internal(format!("provider is_active: {e}")))?;
                seen_ids.insert(id.clone());
                if is_active != 0 {
                    raw_providers.push((id, name));
                }
            }
            drop(t_stream);
        }

        let mut stream = self
            .storage
            .query_store
            .query(
                "SELECT id, name FROM upstream_providers WHERE is_active = 1 ORDER BY id ASC",
                &[],
            )
            .await
            .map_err(|e| IdpError::Internal(format!("provider list: {e}")))?;

        while let Some(item) = stream.next().await {
            let row = item.map_err(|e| IdpError::Internal(format!("provider row: {e}")))?;
            let id: String = row
                .get_by_name("id")
                .map_err(|e| IdpError::Internal(format!("provider id: {e}")))?;
            let name: String = row
                .get_by_name("name")
                .map_err(|e| IdpError::Internal(format!("provider name: {e}")))?;
            if !seen_ids.contains(&id) {
                raw_providers.push((id, name));
            }
        }
        drop(stream);

        let mut providers = Vec::new();
        for (id, name) in raw_providers {
            if let Some(method) = SignInMethod::from_social_provider(&id) {
                let allowed = policy_svc
                    .is_method_enabled(tenant_id.as_deref(), method)
                    .await
                    .map_err(|e| IdpError::Internal(e.to_string()))?;
                if !allowed {
                    continue;
                }
            }
            let encoded_id = urlencoding::encode(&id);
            providers.push(serde_json::json!({
                "id": id,
                "name": name,
                "authorize_url_path": format!("/auth/v1/social/{encoded_id}/authorize"),
            }));
        }

        Ok(HandlerResponse::ok(
            serde_json::json!({ "providers": providers }),
        ))
    }

    /// Start direct first-party social login: `GET /auth/v1/social/{id}/authorize`.
    ///
    /// Generates single-use state, PKCE S256 challenge, and OIDC nonce, stores
    /// the pending session in [`PendingSignInStore`], and redirects to the
    /// upstream provider authorization endpoint.
    ///
    /// # Errors
    ///
    /// Returns [`IdpError`] if social login is disabled, the provider is missing
    /// or inactive, or upstream configuration fails.
    #[tracing::instrument(skip_all)]
    pub async fn social_direct_authorize(
        &self,
        _ctx: &Ctx,
        req: &SimpleIncomingRequest,
    ) -> Result<HandlerResponse, IdpError> {
        if !self.social_login_enabled {
            return Err(IdpError::BadRequest("social login not configured".into()));
        }
        let requested_id = extract_social_provider_param(&req.request_url.url)
            .ok_or_else(|| IdpError::BadRequest("Missing provider ID".into()))?;
        let tenant_id = self.resolve_request_tenant_id(req, None, None).await?;
        if let Some(method) = SignInMethod::from_social_provider(&requested_id) {
            if let Some(denied) = self
                .enforce_sign_in_method(tenant_id.as_deref(), method)
                .await?
            {
                return Ok(denied);
            }
        }
        let provider = self
            .resolve_social_provider(tenant_id.as_deref(), &requested_id)
            .await?;

        let query = extract_query(&req.request_url.url);
        let return_to = query_param(&query, "return_to")
            .or_else(|| query_param(&query, "next"))
            .filter(|path| is_safe_relative_redirect(path))
            .unwrap_or("/")
            .to_string();

        let entropy = self
            .ctx
            .require_env()
            .map_err(|e| IdpError::Internal(e.to_string()))?
            .entropy();
        let callback_url = self.direct_social_callback_url(&provider.id);
        let mut client =
            UpstreamOidcClient::new(provider.clone(), callback_url, Arc::clone(&entropy));
        if provider.discovery_url.is_some() {
            let mut dc = crate::shared::discovery::DiscoveryClient::default();
            client
                .discover_and_configure(&mut dc)
                .await
                .map_err(|e| IdpError::BadRequest(format!("discovery: {e}")))?;
        } else {
            client
                .configure()
                .map_err(|e| IdpError::BadRequest(format!("oauth config: {e}")))?;
        }

        let nonce = if provider.provider_type == ProviderType::Oidc {
            Some(
                crate::shared::oauth::OAuthManager::generate_nonce(entropy.as_ref())
                    .map_err(|e| IdpError::Internal(e.to_string()))?,
            )
        } else {
            None
        };

        let upstream_state = crate::shared::oauth::OAuthManager::generate_state(entropy.as_ref())
            .map_err(|e| IdpError::Internal(e.to_string()))?;
        let (auth_url, pkce) = client
            .authorize_url_with_nonce(&upstream_state, nonce.as_deref())
            .map_err(|e| IdpError::Internal(format!("authorize url: {e}")))?;

        let mut auth_session = UpstreamAuthSession::new(
            upstream_state,
            provider.id.clone(),
            Some(pkce.code_verifier),
            nonce,
            Some(return_to),
            self.config.social_auth_ttl.as_secs(),
            &self.ctx,
        );
        if let Some(tid) = tenant_id {
            auth_session = auth_session.with_tenant_id(tid);
        }
        self.pending_sign_in_store
            .insert(&auth_session)
            .await
            .map_err(|e| IdpError::Internal(format!("session store: {e}")))?;

        Ok(HandlerResponse::redirect(&auth_url))
    }

    /// Exchange an upstream authorization code, verify any OIDC ID token,
    /// fetch userinfo, and provision or link the local user account.
    async fn exchange_and_provision_social_user(
        &self,
        tenant_id: Option<&str>,
        provider: &UpstreamProvider,
        callback_url: String,
        code: &str,
        code_verifier: Option<&str>,
        expected_nonce: Option<&str>,
    ) -> Result<String, IdpError> {
        let entropy = self
            .ctx
            .require_env()
            .map_err(|e| IdpError::Internal(e.to_string()))?
            .entropy();
        let mut client = UpstreamOidcClient::new(provider.clone(), callback_url, entropy);
        if provider.discovery_url.is_some() {
            let mut dc = crate::shared::discovery::DiscoveryClient::default();
            client
                .discover_and_configure(&mut dc)
                .await
                .map_err(|e| IdpError::BadRequest(format!("discovery: {e}")))?;
        } else {
            client
                .configure()
                .map_err(|e| IdpError::BadRequest(format!("oauth config: {e}")))?;
        }

        // Resolve the client secret from the tenant vault when a tenant context
        // is present, falling back to platform vault or legacy provider storage
        // only for platform login. The secret never enters logs or errors.
        let client_secret = self
            .resolve_social_client_secret(tenant_id, provider)
            .await?;
        let token = client
            .exchange_code(
                code,
                code_verifier,
                client_secret.as_ref().map(|secret| secret.as_str()),
            )
            .await
            .map_err(|e| IdpError::BadRequest(format!("token exchange: {e}")))?;

        if provider.provider_type == ProviderType::Oidc {
            self.verify_id_token(&client, provider, &token, expected_nonce)
                .await?;
        }

        let mut profile = client
            .fetch_userinfo(&token.access_token)
            .await
            .map_err(|e| IdpError::BadRequest(format!("userinfo: {e}")))?;

        // GitHub returns `null` for a private email. Its email list is the
        // authoritative source, so read it and never invent an address.
        if provider.id.eq_ignore_ascii_case("github") && profile.email.is_none() {
            let emails = client
                .fetch_github_emails(&token.access_token)
                .await
                .map_err(|e| IdpError::BadRequest(format!("github emails: {e}")))?;
            if let Some(email) = select_github_email(&emails) {
                profile.email = Some(email);
                profile.email_verified = true;
            }
        }

        let provisioning =
            ProvisioningService::new(Arc::clone(&self.storage.query_store), self.ctx.clone());
        let provisioned = provisioning
            .provision(provider, &profile)
            .await
            .map_err(|e| IdpError::Internal(format!("provisioning: {e}")))?;
        Ok(provisioned.user_id().to_string())
    }

    /// Complete direct first-party social login: `GET /auth/v1/social/{id}/callback`.
    ///
    /// Atomically consumes the single-use OAuth state, validates the provider,
    /// exchanges the code with PKCE, verifies any OIDC ID token, provisions or
    /// links the account, sets the browser session cookie, and redirects.
    ///
    /// # Errors
    ///
    /// Returns [`IdpError`] if state is missing/replayed/tampered, PKCE or ID
    /// token validation fails, or upstream exchange fails.
    #[tracing::instrument(skip_all)]
    pub async fn social_direct_callback(
        &self,
        _ctx: &Ctx,
        req: &SimpleIncomingRequest,
    ) -> Result<HandlerResponse, IdpError> {
        if !self.social_login_enabled {
            return Err(IdpError::BadRequest("social login not configured".into()));
        }
        let requested_id = extract_social_provider_param(&req.request_url.url)
            .ok_or_else(|| IdpError::BadRequest("Missing provider ID".into()))?;
        let query = extract_query(&req.request_url.url);
        if let Some(err_code) = query_param(&query, "error") {
            return Err(IdpError::BadRequest(format!(
                "upstream provider returned error: {err_code}"
            )));
        }
        let code = query_param(&query, "code")
            .ok_or_else(|| IdpError::BadRequest("Missing 'code' query param".into()))?;
        let state = query_param(&query, "state")
            .ok_or_else(|| IdpError::BadRequest("Missing 'state' query param".into()))?;

        let session = self
            .pending_sign_in_store
            .take(state, &self.ctx)
            .await
            .map_err(|e| IdpError::BadRequest(format!("session: {e}")))?;

        if !social_provider_ids_match(&requested_id, &session.provider_id) {
            return Err(IdpError::BadRequest(
                "callback provider does not match login session".into(),
            ));
        }

        let effective_tenant = match session.tenant_id.as_deref() {
            Some(tid) => Some(tid.to_string()),
            None => self.resolve_request_tenant_id(req, None, None).await?,
        };
        if let Some(method) = SignInMethod::from_social_provider(&session.provider_id) {
            if let Some(denied) = self
                .enforce_sign_in_method(effective_tenant.as_deref(), method)
                .await?
            {
                return Ok(denied);
            }
        }

        let provider = self
            .resolve_social_provider(effective_tenant.as_deref(), &session.provider_id)
            .await?;

        let user_id = self
            .exchange_and_provision_social_user(
                effective_tenant.as_deref(),
                &provider,
                self.direct_social_callback_url(&provider.id),
                code,
                session.code_verifier.as_deref(),
                session.nonce.as_deref(),
            )
            .await?;

        let pending = PendingLogin {
            auth_method: "social_session".into(),
            client_id: None,
            redirect_uri: session.redirect_to.clone(),
            state: session.app_state.clone(),
            nonce: session.nonce.clone(),
        };
        self.complete_login(&user_id, pending, req).await
    }

    /// Verify the OIDC ID token of a token response.
    ///
    /// The token must exist, carry a valid signature from a key in the
    /// provider's JWKS, name this provider as issuer and audience, and carry
    /// the nonce of the login session. A failure is a `400` with a short
    /// message. The message never holds the token, the code or the nonce.
    async fn verify_id_token(
        &self,
        client: &UpstreamOidcClient,
        provider: &UpstreamProvider,
        token: &OAuthToken,
        expected_nonce: Option<&str>,
    ) -> Result<(), IdpError> {
        let id_token = token
            .id_token
            .as_deref()
            .ok_or_else(|| IdpError::BadRequest("the token response has no id_token".into()))?;
        let discovery = client
            .discovery()
            .ok_or_else(|| IdpError::BadRequest("the provider has no discovery document".into()))?;
        let expected_nonce = expected_nonce
            .ok_or_else(|| IdpError::BadRequest("the login session has no nonce".into()))?;

        let mut manager = JwksManager::new(discovery.jwks_url(), None, self.ctx.clone());
        let keys = manager
            .get()
            .await
            .map_err(|e| IdpError::BadRequest(format!("the token keys are not available: {e}")))?;
        let key = match id_token_key_id(id_token).as_deref() {
            Some(kid) => keys
                .find_by_kid(kid)
                .ok_or_else(|| IdpError::BadRequest("the id_token names an unknown key".into()))?,
            None => keys.keys.first().ok_or_else(|| {
                IdpError::BadRequest("the provider published no token key".into())
            })?,
        };
        let verifier = key
            .to_verifier(Some(&discovery.issuer), Some(&provider.client_id))
            .map_err(|_| IdpError::BadRequest("the token key is not usable".into()))?;
        let now = u64::try_from(crate::shared::clock::now_seconds(&self.ctx)).unwrap_or(0);
        let claims = verifier
            .verify_at(id_token, now)
            .map_err(|_| IdpError::BadRequest("the id_token is not valid".into()))?;
        if !claims.verify_nonce(expected_nonce) {
            return Err(IdpError::BadRequest(
                "the id_token nonce does not match the login session".into(),
            ));
        }
        Ok(())
    }

    /// `GET /authorize?provider=google&state=...&redirect_uri=...`
    ///
    /// # Errors
    ///
    /// Returns [`IdpError`] if the request is not valid or a storage or service call fails.
    pub async fn social_authorize(
        &self,
        _ctx: &Ctx,
        req: &SimpleIncomingRequest,
    ) -> Result<HandlerResponse, IdpError> {
        if !self.social_login_enabled {
            return Err(IdpError::BadRequest("social login not configured".into()));
        }
        let query = extract_query(&req.request_url.url);

        let provider_id = query_param(&query, "provider")
            .ok_or_else(|| IdpError::BadRequest("Missing 'provider' query param".into()))?;
        let app_state = query_param(&query, "state").unwrap_or_default().to_string();
        let app_redirect_uri = query_param(&query, "redirect_uri")
            .ok_or_else(|| IdpError::BadRequest("Missing 'redirect_uri' query param".into()))?;

        // The authorization code is sent to this URI at the end of the login:
        // it must be one the client registered (exact match), like in `login`.
        let client_id = query_param(&query, "client_id")
            .ok_or_else(|| IdpError::BadRequest("Missing 'client_id' query param".into()))?;
        let tenant_id = self
            .resolve_request_tenant_id(req, None, Some(client_id))
            .await?;
        if let Some(method) = SignInMethod::from_social_provider(provider_id) {
            if let Some(denied) = self
                .enforce_sign_in_method(tenant_id.as_deref(), method)
                .await?
            {
                return Ok(denied);
            }
        }
        let app_client = find_client_by_id(self.storage.query_store.as_ref(), client_id)
            .await?
            .ok_or_else(|| IdpError::BadRequest("Unknown client_id".into()))?;
        if !app_client.allows_redirect(app_redirect_uri) {
            return Err(IdpError::BadRequest("redirect_uri not allowed".into()));
        }

        let provider = self
            .resolve_social_provider(tenant_id.as_deref(), provider_id)
            .await?;

        let entropy = self
            .ctx
            .require_env()
            .map_err(|e| IdpError::Internal(e.to_string()))?
            .entropy();
        let mut client = UpstreamOidcClient::new(
            provider.clone(),
            self.upstream_callback_url(provider_id),
            Arc::clone(&entropy),
        );
        if provider.discovery_url.is_some() {
            let mut dc = crate::shared::discovery::DiscoveryClient::default();
            client
                .discover_and_configure(&mut dc)
                .await
                .map_err(|e| IdpError::BadRequest(format!("discovery: {e}")))?;
        } else {
            client
                .configure()
                .map_err(|e| IdpError::BadRequest(format!("oauth config: {e}")))?;
        }

        // The nonce is made here and stored in the session, so the upstream
        // authorize request and the ID token check use the same value.
        let nonce = if provider.provider_type == ProviderType::Oidc {
            Some(
                crate::shared::oauth::OAuthManager::generate_nonce(entropy.as_ref())
                    .map_err(|e| IdpError::Internal(e.to_string()))?,
            )
        } else {
            None
        };

        let upstream_state = crate::shared::oauth::OAuthManager::generate_state(entropy.as_ref())
            .map_err(|e| IdpError::Internal(e.to_string()))?;
        let (auth_url, pkce) = client
            .authorize_url_with_nonce(&upstream_state, nonce.as_deref())
            .map_err(|e| IdpError::Internal(format!("authorize url: {e}")))?;

        let mut auth_session = UpstreamAuthSession::with_app_state(
            upstream_state,
            provider_id.to_string(),
            Some(pkce.code_verifier),
            nonce,
            Some(app_redirect_uri.to_string()),
            self.config.social_auth_ttl.as_secs(),
            if app_state.is_empty() {
                None
            } else {
                Some(app_state)
            },
            &self.ctx,
        )
        .with_client_id(client_id);
        if let Some(tid) = tenant_id {
            auth_session = auth_session.with_tenant_id(tid);
        }
        self.pending_sign_in_store
            .insert(&auth_session)
            .await
            .map_err(|e| IdpError::Internal(format!("session store: {e}")))?;

        Ok(HandlerResponse::redirect(&auth_url))
    }

    /// `GET /callback?provider=google&code=...&state=...`
    ///
    /// # Errors
    ///
    /// Returns [`IdpError`] if the request is not valid or a storage or service call fails.
    pub async fn social_callback(
        &self,
        _ctx: &Ctx,
        req: &SimpleIncomingRequest,
    ) -> Result<HandlerResponse, IdpError> {
        if !self.social_login_enabled {
            return Err(IdpError::BadRequest("social login not configured".into()));
        }
        let query = extract_query(&req.request_url.url);

        let code = query_param(&query, "code")
            .ok_or_else(|| IdpError::BadRequest("Missing 'code' query param".into()))?;
        let state = query_param(&query, "state")
            .ok_or_else(|| IdpError::BadRequest("Missing 'state' query param".into()))?;

        let session = self
            .pending_sign_in_store
            .take(state, &self.ctx)
            .await
            .map_err(|e| IdpError::BadRequest(format!("session: {e}")))?;

        if let Some(callback_provider) = query_param(&query, "provider") {
            if !social_provider_ids_match(callback_provider, &session.provider_id) {
                return Err(IdpError::BadRequest(
                    "callback provider does not match login session".into(),
                ));
            }
        }

        let effective_tenant = match session.tenant_id.as_deref() {
            Some(tid) => Some(tid.to_string()),
            None => {
                self.resolve_request_tenant_id(req, None, session.client_id.as_deref())
                    .await?
            }
        };
        if let Some(method) = SignInMethod::from_social_provider(&session.provider_id) {
            if let Some(denied) = self
                .enforce_sign_in_method(effective_tenant.as_deref(), method)
                .await?
            {
                return Ok(denied);
            }
        }

        let provider = self
            .resolve_social_provider(effective_tenant.as_deref(), &session.provider_id)
            .await?;

        let user_id = self
            .exchange_and_provision_social_user(
                effective_tenant.as_deref(),
                &provider,
                self.upstream_callback_url(&session.provider_id),
                code,
                session.code_verifier.as_deref(),
                session.nonce.as_deref(),
            )
            .await?;

        let pending = PendingLogin {
            auth_method: "social".into(),
            client_id: session.client_id.clone(),
            redirect_uri: session.redirect_to.clone(),
            state: session.app_state.clone(),
            nonce: session.nonce.clone(),
        };
        self.complete_login(&user_id, pending, req).await
    }

    // ── Passwordless email login (magic links and email OTPs) ─────────────

    /// Build the passwordless email login service for this handler core.
    fn email_login_service(&self) -> EmailLoginService {
        EmailLoginService::new(
            Arc::clone(&self.storage.query_store),
            Arc::clone(&self.config),
            self.email_sender.clone(),
            self.ctx.clone(),
        )
    }

    /// Request a single-use magic link: `POST /auth/v1/magic-link/request`.
    ///
    /// # Errors
    ///
    /// Returns [`IdpError`] if the request body is invalid, email delivery is
    /// unavailable, or storage fails.
    #[tracing::instrument(skip_all)]
    pub async fn magic_link_request(
        &self,
        _ctx: &Ctx,
        req: &SimpleIncomingRequest,
    ) -> Result<HandlerResponse, IdpError> {
        let body = extract_body_text(req.body.as_ref());
        let payload: serde_json::Value = serde_json::from_str(&body)
            .map_err(|e| IdpError::BadRequest(format!("Invalid JSON: {e}")))?;
        let tenant_id = self
            .resolve_request_tenant_id(
                req,
                json_tenant_field(&payload),
                payload.get("client_id").and_then(|v| v.as_str()),
            )
            .await?;
        if let Some(denied) = self
            .enforce_sign_in_method(tenant_id.as_deref(), SignInMethod::EmailMagicLink)
            .await?
        {
            return Ok(denied);
        }
        let email = payload
            .get("email")
            .and_then(|v| v.as_str())
            .ok_or_else(|| IdpError::BadRequest("Missing email".into()))?;
        let ip =
            request_header(req, "x-forwarded-for").or_else(|| request_header(req, "x-real-ip"));
        let ua = request_header(req, "user-agent");

        self.email_login_service()
            .request_magic_link(email, ip.as_deref(), ua.as_deref())
            .await?;

        Ok(HandlerResponse::accepted(serde_json::json!({
            "status": "magic_link_requested",
            "message": "If the email exists, a sign-in link has been sent.",
        })))
    }

    /// Verify a single-use magic link: `POST /auth/v1/magic-link/verify`.
    ///
    /// # Errors
    ///
    /// Returns [`IdpError`] if the token is missing, invalid, expired, already
    /// consumed, or the user is inactive.
    #[tracing::instrument(skip_all)]
    pub async fn magic_link_verify(
        &self,
        _ctx: &Ctx,
        req: &SimpleIncomingRequest,
    ) -> Result<HandlerResponse, IdpError> {
        let body = extract_body_text(req.body.as_ref());
        let (token, body_tenant, body_client_id) = if body.trim().is_empty() {
            let query = extract_query(&req.request_url.url);
            (
                query_param(&query, "token").map(String::from),
                None,
                None,
            )
        } else {
            let payload: serde_json::Value = serde_json::from_str(&body)
                .map_err(|e| IdpError::BadRequest(format!("Invalid JSON: {e}")))?;
            (
                payload
                    .get("token")
                    .and_then(|v| v.as_str())
                    .map(String::from),
                json_tenant_field(&payload).map(String::from),
                payload
                    .get("client_id")
                    .and_then(|v| v.as_str())
                    .map(String::from),
            )
        };
        let tenant_id = self
            .resolve_request_tenant_id(req, body_tenant.as_deref(), body_client_id.as_deref())
            .await?;
        if let Some(denied) = self
            .enforce_sign_in_method(tenant_id.as_deref(), SignInMethod::EmailMagicLink)
            .await?
        {
            return Ok(denied);
        }
        let token = token.ok_or_else(|| IdpError::BadRequest("Missing token".into()))?;

        let user = self.email_login_service().verify_magic_link(&token).await?;

        self.complete_login(&user.id, passkey_pending("magic_link"), req)
            .await
    }

    /// Request an email one-time password (OTP): `POST /auth/v1/email-otp/request`.
    ///
    /// # Errors
    ///
    /// Returns [`IdpError`] if the request body is invalid, email delivery is
    /// unavailable, or storage fails.
    #[tracing::instrument(skip_all)]
    pub async fn email_otp_request(
        &self,
        _ctx: &Ctx,
        req: &SimpleIncomingRequest,
    ) -> Result<HandlerResponse, IdpError> {
        let body = extract_body_text(req.body.as_ref());
        let payload: serde_json::Value = serde_json::from_str(&body)
            .map_err(|e| IdpError::BadRequest(format!("Invalid JSON: {e}")))?;
        let tenant_id = self
            .resolve_request_tenant_id(
                req,
                json_tenant_field(&payload),
                payload.get("client_id").and_then(|v| v.as_str()),
            )
            .await?;
        if let Some(denied) = self
            .enforce_sign_in_method(tenant_id.as_deref(), SignInMethod::EmailOtp)
            .await?
        {
            return Ok(denied);
        }
        let email = payload
            .get("email")
            .and_then(|v| v.as_str())
            .ok_or_else(|| IdpError::BadRequest("Missing email".into()))?;

        self.email_login_service().request_email_otp(email).await?;

        Ok(HandlerResponse::accepted(serde_json::json!({
            "status": "email_otp_requested",
            "message": "If the email exists, a verification code has been sent.",
        })))
    }

    /// Verify an email OTP: `POST /auth/v1/email-otp/verify`.
    ///
    /// # Errors
    ///
    /// Returns [`IdpError`] if fields are missing, attempts are exhausted, the
    /// code is invalid or expired, or the user is inactive.
    #[tracing::instrument(skip_all)]
    pub async fn email_otp_verify(
        &self,
        _ctx: &Ctx,
        req: &SimpleIncomingRequest,
    ) -> Result<HandlerResponse, IdpError> {
        let body = extract_body_text(req.body.as_ref());
        let payload: serde_json::Value = serde_json::from_str(&body)
            .map_err(|e| IdpError::BadRequest(format!("Invalid JSON: {e}")))?;
        let tenant_id = self
            .resolve_request_tenant_id(
                req,
                json_tenant_field(&payload),
                payload.get("client_id").and_then(|v| v.as_str()),
            )
            .await?;
        if let Some(denied) = self
            .enforce_sign_in_method(tenant_id.as_deref(), SignInMethod::EmailOtp)
            .await?
        {
            return Ok(denied);
        }
        let email = payload
            .get("email")
            .and_then(|v| v.as_str())
            .ok_or_else(|| IdpError::BadRequest("Missing email".into()))?;
        let code = payload
            .get("code")
            .and_then(|v| v.as_str())
            .ok_or_else(|| IdpError::BadRequest("Missing code".into()))?;

        let user = self
            .email_login_service()
            .verify_email_otp(email, code)
            .await?;

        self.complete_login(&user.id, passkey_pending("email_otp"), req)
            .await
    }

    // ── Upstream provider administration ──────────────────────────────────

    fn require_provider_service(&self) -> Result<&ProviderService<dyn QueryStore>, IdpError> {
        self.provider_service.as_deref().ok_or_else(|| {
            IdpError::ServiceUnavailable("provider service is not configured".into())
        })
    }

    /// List all upstream providers: `GET /auth/v1/admin/providers`.
    ///
    /// # Errors
    ///
    /// Returns [`IdpError::ServiceUnavailable`] if `provider_service` is not
    /// configured, or [`IdpError`] on storage failure.
    #[tracing::instrument(skip_all)]
    pub async fn admin_list_providers(
        &self,
        _ctx: &Ctx,
        _req: &SimpleIncomingRequest,
    ) -> Result<HandlerResponse, IdpError> {
        let svc = self.require_provider_service()?;
        provider_admin::list_all(svc).await
    }

    /// Create an upstream provider: `POST /auth/v1/admin/providers`.
    ///
    /// # Errors
    ///
    /// Returns [`IdpError::ServiceUnavailable`] if `provider_service` is not
    /// configured, or [`IdpError`] on invalid body or storage failure.
    #[tracing::instrument(skip_all)]
    pub async fn admin_create_provider(
        &self,
        _ctx: &Ctx,
        req: &SimpleIncomingRequest,
    ) -> Result<HandlerResponse, IdpError> {
        let svc = self.require_provider_service()?;
        let body = req
            .body
            .as_ref()
            .ok_or_else(|| IdpError::BadRequest("empty body".into()))?;
        let parsed: CreateProviderRequest = provider_admin::parse_body(body)?;
        provider_admin::create(svc, parsed).await
    }

    /// Get one upstream provider: `GET /auth/v1/admin/providers/{id}`.
    ///
    /// # Errors
    ///
    /// Returns [`IdpError::ServiceUnavailable`] if `provider_service` is not
    /// configured, or [`IdpError`] if missing or storage fails.
    #[tracing::instrument(skip_all)]
    pub async fn admin_get_provider(
        &self,
        _ctx: &Ctx,
        req: &SimpleIncomingRequest,
    ) -> Result<HandlerResponse, IdpError> {
        let svc = self.require_provider_service()?;
        let id = extract_path_param(&req.request_url.url, "/auth/v1/admin/providers/")
            .ok_or_else(|| IdpError::BadRequest("Missing provider ID".into()))?;
        provider_admin::get_one(svc, &id).await
    }

    /// Update an upstream provider: `PUT /auth/v1/admin/providers/{id}`.
    ///
    /// # Errors
    ///
    /// Returns [`IdpError::ServiceUnavailable`] if `provider_service` is not
    /// configured, or [`IdpError`] on invalid body or storage failure.
    #[tracing::instrument(skip_all)]
    pub async fn admin_update_provider(
        &self,
        _ctx: &Ctx,
        req: &SimpleIncomingRequest,
    ) -> Result<HandlerResponse, IdpError> {
        let svc = self.require_provider_service()?;
        let id = extract_path_param(&req.request_url.url, "/auth/v1/admin/providers/")
            .ok_or_else(|| IdpError::BadRequest("Missing provider ID".into()))?;
        let body = req
            .body
            .as_ref()
            .ok_or_else(|| IdpError::BadRequest("empty body".into()))?;
        let parsed: CreateProviderRequest = provider_admin::parse_body(body)?;
        provider_admin::update(svc, &id, parsed).await
    }

    /// Delete an upstream provider: `DELETE /auth/v1/admin/providers/{id}`.
    ///
    /// # Errors
    ///
    /// Returns [`IdpError::ServiceUnavailable`] if `provider_service` is not
    /// configured, or [`IdpError`] on storage failure.
    #[tracing::instrument(skip_all)]
    pub async fn admin_delete_provider(
        &self,
        _ctx: &Ctx,
        req: &SimpleIncomingRequest,
    ) -> Result<HandlerResponse, IdpError> {
        let svc = self.require_provider_service()?;
        let id = extract_path_param(&req.request_url.url, "/auth/v1/admin/providers/")
            .ok_or_else(|| IdpError::BadRequest("Missing provider ID".into()))?;
        provider_admin::delete(svc, &id).await
    }

    /// Rotate an upstream provider client secret:
    /// `PUT /auth/v1/admin/providers/{id}/secret`.
    ///
    /// # Errors
    ///
    /// Returns [`IdpError::ServiceUnavailable`] if `provider_service` is not
    /// configured, or [`IdpError`] on invalid body or storage failure.
    #[tracing::instrument(skip_all)]
    pub async fn admin_set_provider_secret(
        &self,
        _ctx: &Ctx,
        req: &SimpleIncomingRequest,
    ) -> Result<HandlerResponse, IdpError> {
        let svc = self.require_provider_service()?;
        let id = extract_path_param(&req.request_url.url, "/auth/v1/admin/providers/")
            .ok_or_else(|| IdpError::BadRequest("Missing provider ID".into()))?;
        let body = req
            .body
            .as_ref()
            .ok_or_else(|| IdpError::BadRequest("empty body".into()))?;
        let parsed: SetSecretRequest = provider_admin::parse_body(body)?;
        provider_admin::set_secret(svc, &id, parsed).await
    }

    /// Authenticate the caller from a session cookie or bearer access token.
    ///
    /// Always loads the user from primary SQL storage and rejects deleted,
    /// disabled, or locked accounts (except logout for locked accounts).
    async fn authenticate_caller(
        &self,
        req: &SimpleIncomingRequest,
        route: Route,
    ) -> Result<CallerIdentity, IdpError> {
        let cookie_name = self.session_service.token_cookie_name();
        if let Some(token) = request_cookie(req, cookie_name) {
            if let Some(session) = self
                .session_service
                .get_session(&token)
                .await
                .map_err(|e| IdpError::Internal(e.to_string()))?
            {
                let Some(user) =
                    storage::find_user_by_id(self.storage.query_store.as_ref(), &session.user_id)
                        .await?
                else {
                    return Err(IdpError::Unauthorized("Account not found".into()));
                };
                if user.is_deleted() || user.is_disabled() {
                    return Err(IdpError::Unauthorized(
                        "Account is disabled or deleted".into(),
                    ));
                }
                if route != Route::Logout && user.is_locked(&self.ctx) {
                    return Err(IdpError::Locked(user.locked_until.unwrap_or(0)));
                }
                let is_super_admin = crate::server::services::tenant_cedar::is_super_admin(
                    self.storage.query_store.as_ref(),
                    &user.id,
                )
                .await
                .unwrap_or(false);
                return Ok(CallerIdentity {
                    kind: CredentialKind::BrowserSession,
                    subject: user.id.clone(),
                    scopes: Vec::new(),
                    audience: None,
                    is_admin: user.is_admin(&self.config) || is_super_admin,
                    session_id: Some(session.id),
                });
            }
        }

        if let Some(header) = request_header(req, "authorization") {
            if let Some(token) = crate::shared::middleware::extract_bearer_token(Some(&header)) {
                if let Ok(claims) = self.token_service.verify_access_token(&token) {
                    let iss = claims.get("iss").and_then(|v| v.as_str()).unwrap_or("");
                    if iss != self.config.issuer_url {
                        return Err(IdpError::Unauthorized("Invalid token issuer".into()));
                    }
                    let sub = claims
                        .get("sub")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();
                    let client_id = claims
                        .get("client_id")
                        .and_then(|v| v.as_str())
                        .unwrap_or("");
                    let scopes = claims
                        .get("scope")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .split_whitespace()
                        .map(String::from)
                        .collect();
                    let audience = claims
                        .get("aud")
                        .and_then(|v| v.as_str())
                        .filter(|s| !s.is_empty())
                        .map(String::from);

                    if let Some(user) =
                        storage::find_user_by_id(self.storage.query_store.as_ref(), &sub).await?
                    {
                        ensure_user_active(&user, &self.ctx)?;
                        let kind = credential_kind_from_claims(&claims);
                        return Ok(CallerIdentity {
                            kind,
                            subject: user.id.clone(),
                            scopes,
                            audience,
                            is_admin: user.is_admin(&self.config),
                            session_id: None,
                        });
                    }
                    if !client_id.is_empty() && client_id == sub {
                        return Ok(CallerIdentity {
                            kind: CredentialKind::ServiceToken,
                            subject: sub,
                            scopes,
                            audience,
                            is_admin: false,
                            session_id: None,
                        });
                    }
                    return Err(IdpError::Unauthorized("Account not found".into()));
                }
            }
        }

        Ok(CallerIdentity::anonymous())
    }

    /// Check same-origin CSRF headers for cookie-authenticated mutations.
    fn check_csrf_for_cookie_mutation(
        &self,
        req: &SimpleIncomingRequest,
        caller: &CallerIdentity,
    ) -> Result<(), IdpError> {
        if !caller.is_session() {
            return Ok(());
        }
        let is_mutation = matches!(
            req.method,
            foundation_http::SimpleMethod::POST
                | foundation_http::SimpleMethod::PUT
                | foundation_http::SimpleMethod::DELETE
        );
        if !is_mutation {
            return Ok(());
        }

        let allowed = self.config.effective_allowed_origins();
        let sec_fetch_site = request_header(req, "sec-fetch-site");
        let origin = request_header(req, "origin");
        let referer = request_header(req, "referer");

        if let Some(site) = sec_fetch_site.as_deref() {
            if !site.trim().eq_ignore_ascii_case("same-origin") {
                return Err(IdpError::Forbidden("Cross-site request blocked".into()));
            }
        }
        if let Some(raw_origin) = origin.as_deref() {
            let normalized = normalize_origin(raw_origin)
                .ok_or_else(|| IdpError::Forbidden("Invalid Origin header".into()))?;
            if !allowed.iter().any(|a| a == &normalized) {
                return Err(IdpError::Forbidden("Cross-origin request blocked".into()));
            }
        }
        if let Some(raw_referer) = referer.as_deref() {
            let normalized = normalize_origin(raw_referer)
                .ok_or_else(|| IdpError::Forbidden("Invalid Referer header".into()))?;
            if !allowed.iter().any(|a| a == &normalized) {
                return Err(IdpError::Forbidden("Cross-origin Referer blocked".into()));
            }
        }
        if self.config.strict_csrf_headers && origin.is_none() && sec_fetch_site.is_none() {
            return Err(IdpError::Forbidden(
                "Missing Origin or Sec-Fetch-Site header".into(),
            ));
        }
        Ok(())
    }

    /// Enforce the route's default-deny [`RouteAccessPolicy`] before dispatch.
    #[tracing::instrument(skip_all, fields(route = ?route))]
    async fn authorize_route(
        &self,
        route: Route,
        req: &SimpleIncomingRequest,
    ) -> Result<CallerIdentity, IdpError> {
        match route.policy() {
            RouteAccessPolicy::Public | RouteAccessPolicy::ClientAuth => {
                Ok(CallerIdentity::anonymous())
            }
            RouteAccessPolicy::Authenticated {
                allow_bearer,
                required_scope,
                require_self_or_admin,
            } => {
                let caller = self.authenticate_caller(req, route).await?;
                if route == Route::TosAccept && caller.is_anonymous() && has_tos_await_code(req) {
                    return Ok(caller);
                }
                if caller.is_anonymous() {
                    if route == Route::Userinfo {
                        return Err(IdpError::Unauthorized("Bearer token required".into()));
                    }
                    return Err(IdpError::Unauthorized("Authentication required".into()));
                }
                self.check_csrf_for_cookie_mutation(req, &caller)?;
                if !allow_bearer && !caller.is_session() {
                    warn!(route = ?route, kind = ?caller.kind, "rejected disallowed credential kind");
                    return Err(IdpError::Forbidden(
                        "Bearer credentials are not allowed for this endpoint".into(),
                    ));
                }
                if let Some(scope) = required_scope {
                    if !caller.is_session() && !caller.has_scope(scope) {
                        return Err(IdpError::Forbidden(format!(
                            "Missing required scope: {scope}"
                        )));
                    }
                }
                if require_self_or_admin {
                    let target_id = extract_path_param(&req.request_url.url, "/auth/v1/users/")
                        .ok_or_else(|| IdpError::BadRequest("Missing user ID".into()))?;
                    if !caller.is_self_or_admin(&target_id) {
                        return Err(IdpError::Forbidden(
                            "Forbidden: insufficient ownership or admin rights".into(),
                        ));
                    }
                }
                if matches!(route, Route::DeletePasskey | Route::RenamePasskey) {
                    let passkey_id = extract_path_param(&req.request_url.url, "/auth/v1/webauthn/")
                        .ok_or_else(|| IdpError::BadRequest("Missing passkey ID".into()))?;
                    let passkey =
                        storage::find_passkey_by_id(self.storage.query_store.as_ref(), &passkey_id)
                            .await?
                            .ok_or_else(|| IdpError::NotFound("Passkey not found".into()))?;
                    if !caller.is_self_or_admin(&passkey.user_id) {
                        return Err(IdpError::Forbidden(
                            "Forbidden: passkey belongs to another user".into(),
                        ));
                    }
                }
                Ok(caller)
            }
            RouteAccessPolicy::Admin { allow_bearer } => {
                let caller = self.authenticate_caller(req, route).await?;
                if caller.is_anonymous() {
                    return Err(IdpError::Unauthorized("Authentication required".into()));
                }
                self.check_csrf_for_cookie_mutation(req, &caller)?;
                if !allow_bearer && !caller.is_session() {
                    return Err(IdpError::Forbidden(
                        "Bearer credentials are not allowed for this endpoint".into(),
                    ));
                }
                if !caller.is_admin {
                    return Err(IdpError::Forbidden("Admin privilege required".into()));
                }
                Ok(caller)
            }
        }
    }

    /// Execute a mutating route behind the fail-closed audit door.
    #[tracing::instrument(skip_all, fields(route = ?route))]
    async fn audit_door<F, Fut>(
        &self,
        route: Route,
        caller: &CallerIdentity,
        req: &SimpleIncomingRequest,
        op: F,
    ) -> Result<HandlerResponse, IdpError>
    where
        F: FnOnce() -> Fut,
        Fut: std::future::Future<Output = Result<HandlerResponse, IdpError>>,
    {
        let Some((action, resource_type)) = route.audit_metadata() else {
            return op().await;
        };
        let audit_id = self
            .ctx
            .require_env()
            .map_err(|e| IdpError::AuditUnavailable(e.to_string()))?
            .ids()
            .next_id()
            .to_string();
        let record = AuditRecord {
            id: audit_id,
            actor_id: (!caller.subject.is_empty()).then(|| caller.subject.clone()),
            action: action.to_string(),
            resource_type: resource_type.to_string(),
            resource_id: audit_resource_id(route, caller, req),
            ip_address: request_header(req, "x-forwarded-for")
                .or_else(|| request_header(req, "x-real-ip")),
            user_agent: request_header(req, "user-agent"),
            metadata: serde_json::json!({
                "credential_kind": format!("{:?}", caller.kind),
            }),
            created_at: now_millis(&self.ctx),
            outcome: AuditOutcome::Pending,
            detail: None,
        };

        let recorded = match self.audit_sink.record_pending(&record).await {
            Ok(()) => true,
            Err(err) if self.config.audit_required => {
                error!(error = %err, action = %record.action, "aborting mutation: audit pending write failed");
                return Err(IdpError::AuditUnavailable(err.to_string()));
            }
            Err(err) => {
                warn!(error = %err, action = %record.action, "audit pending write failed while audit_required is false");
                false
            }
        };

        let result = op().await;
        if recorded {
            match &result {
                Ok(resp) => {
                    let detail = format!("status={}", resp.status);
                    if let Err(err) = self
                        .audit_sink
                        .mark_succeeded(&record.id, Some(&detail))
                        .await
                    {
                        warn!(error = %err, audit_id = %record.id, "failed to mark audit record succeeded");
                    }
                }
                Err(err) => {
                    let msg = truncate_error(&err.to_string(), self.config.max_audit_error_chars);
                    if let Err(audit_err) = self.audit_sink.mark_failed(&record.id, &msg).await {
                        warn!(error = %audit_err, audit_id = %record.id, "failed to mark audit record failed");
                    }
                }
            }
        }
        result
    }

    /// Dispatch: find the route for the method and path in the route table
    /// ([`route_for`]), enforce its access policy, wrap mutations in the audit
    /// door, and call its handler. No route is a 404.
    ///
    /// # Errors
    ///
    /// Returns [`IdpError`] if the request is not valid, unauthorized,
    /// forbidden, audit storage is unavailable, or a storage/service call fails.
    // Single top-to-bottom dispatch match over every `Route` variant.
    #[allow(clippy::too_many_lines)]
    #[tracing::instrument(skip_all, fields(method = %req.method, path = %req.request_url.url))]
    pub async fn dispatch(
        &self,
        ctx: &Ctx,
        req: &SimpleIncomingRequest,
    ) -> Result<HandlerResponse, IdpError> {
        let path = req.request_url.url.as_str();
        let path = path.split('?').next().unwrap_or(path);
        let route = route_for(&req.method, path)
            .ok_or_else(|| IdpError::NotFound(format!("Unknown endpoint: {path}")))?;
        let caller = self.authorize_route(route, req).await?;

        match route {
            Route::Discovery => self.discovery(ctx, req),
            Route::Jwks => self.jwks(ctx, req),
            // F011: social login starts at /authorize?provider=X
            Route::Authorize if has_query_param("provider", req) => {
                self.social_authorize(ctx, req).await
            }
            Route::Authorize => self.authorize(ctx, req).await,
            Route::Callback if has_query_param("provider", req) => {
                self.social_callback(ctx, req).await
            }
            Route::Callback => Err(IdpError::NotFound(format!("Unknown endpoint: {path}"))),
            Route::Token => self.token(ctx, req).await,
            Route::Userinfo => self.userinfo(ctx, req),
            Route::Introspect => self.introspect(ctx, req),
            Route::DeviceAuthorize => self.device_authorize(ctx, req).await,
            Route::Login => self.login(ctx, req).await,
            Route::Mfa => self.mfa(ctx, req).await,
            Route::TotpEnrollStart => {
                Box::pin(self.audit_door(route, &caller, req, || self.totp_enroll_start(ctx, req)))
                    .await
            }
            Route::TotpEnrollConfirm => {
                Box::pin(
                    self.audit_door(route, &caller, req, || self.totp_enroll_confirm(ctx, req)),
                )
                .await
            }
            Route::Logout => {
                Box::pin(self.audit_door(route, &caller, req, || self.logout(ctx, req))).await
            }
            Route::Register => self.register(ctx, req).await,
            Route::DevRegister => self.dev_register(ctx, req).await,
            Route::RequestPasswordReset => self.request_password_reset(ctx, req).await,
            Route::SetPassword => {
                Box::pin(self.audit_door(route, &caller, req, || self.set_password(ctx, req))).await
            }
            Route::PowChallenge => self.pow_challenge(ctx, req).await,
            Route::PowSolve => self.pow_solve(ctx, req).await,
            Route::TemplateConfig => self.template_config(ctx, req),
            Route::PasswordPolicy => self.password_policy(ctx, req),
            Route::GetUser => self.get_user(ctx, req).await,
            Route::UpdateUser => {
                Box::pin(self.audit_door(route, &caller, req, || self.update_user(ctx, req))).await
            }
            Route::ChangePassword => {
                Box::pin(self.audit_door(route, &caller, req, || self.change_password(ctx, req)))
                    .await
            }
            Route::ListSessions => self.list_sessions(ctx, req).await,
            Route::RevokeUser => {
                Box::pin(self.audit_door(route, &caller, req, || self.revoke_user(ctx, req))).await
            }
            Route::WebauthnRegisterStart => {
                let body = extract_body_text(req.body.as_ref());
                let start_req: serde_json::Value = serde_json::from_str(&body)
                    .map_err(|e| IdpError::BadRequest(format!("Invalid JSON: {e}")))?;
                let target_user_id = start_req
                    .get("user_id")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| IdpError::BadRequest("Missing user_id".into()))?;
                if !caller.is_self_or_admin(target_user_id) {
                    return Err(IdpError::Forbidden(
                        "Forbidden: cannot register a passkey for another user".into(),
                    ));
                }
                self.webauthn_register_start(ctx, req).await
            }
            Route::WebauthnRegisterFinish => {
                Box::pin(self.audit_door(route, &caller, req, || {
                    self.webauthn_register_finish(ctx, req)
                }))
                .await
            }
            Route::WebauthnAuthStart => self.webauthn_auth_start(ctx, req).await,
            Route::WebauthnAuthFinish => self.webauthn_auth_finish(ctx, req).await,
            Route::DeletePasskey => {
                Box::pin(self.audit_door(route, &caller, req, || self.delete_passkey(ctx, req)))
                    .await
            }
            Route::RenamePasskey => {
                Box::pin(self.audit_door(route, &caller, req, || self.rename_passkey(ctx, req)))
                    .await
            }
            Route::PasskeyLoginStart => self.passkey_login_start(ctx, req).await,
            Route::PasskeyLoginFinish => self.passkey_login_finish(ctx, req).await,
            Route::TosLatest => self.tos_latest(ctx, req).await,
            Route::TosAccept => {
                Box::pin(self.audit_door(route, &caller, req, || self.tos_accept(ctx, req))).await
            }
            Route::MagicLinkRequest => {
                Box::pin(self.audit_door(route, &caller, req, || self.magic_link_request(ctx, req)))
                    .await
            }
            Route::MagicLinkVerify => {
                Box::pin(self.audit_door(route, &caller, req, || self.magic_link_verify(ctx, req)))
                    .await
            }
            Route::EmailOtpRequest => {
                Box::pin(self.audit_door(route, &caller, req, || self.email_otp_request(ctx, req)))
                    .await
            }
            Route::EmailOtpVerify => {
                Box::pin(self.audit_door(route, &caller, req, || self.email_otp_verify(ctx, req)))
                    .await
            }
            Route::SocialProviders => self.social_providers(ctx, req).await,
            Route::SocialAuthorize => self.social_direct_authorize(ctx, req).await,
            Route::SocialCallback => self.social_direct_callback(ctx, req).await,
            Route::AdminListProviders => self.admin_list_providers(ctx, req).await,
            Route::AdminCreateProvider => {
                Box::pin(
                    self.audit_door(route, &caller, req, || self.admin_create_provider(ctx, req)),
                )
                .await
            }
            Route::AdminGetProvider => self.admin_get_provider(ctx, req).await,
            Route::AdminUpdateProvider => {
                Box::pin(
                    self.audit_door(route, &caller, req, || self.admin_update_provider(ctx, req)),
                )
                .await
            }
            Route::AdminDeleteProvider => {
                Box::pin(
                    self.audit_door(route, &caller, req, || self.admin_delete_provider(ctx, req)),
                )
                .await
            }
            Route::AdminSetProviderSecret => {
                Box::pin(self.audit_door(route, &caller, req, || {
                    self.admin_set_provider_secret(ctx, req)
                }))
                .await
            }
            Route::PlatformOwnershipStatus => {
                multitenancy::platform_ownership_status(
                    &self.config,
                    &self.storage,
                    self.email_sender.as_ref(),
                    &self.ctx,
                )
                .await
            }
            Route::PlatformOwnershipStart => {
                let session_caller = self.authenticate_caller(req, route).await?;
                self.check_csrf_for_cookie_mutation(req, &session_caller)?;
                Box::pin(self.audit_door(route, &session_caller, req, || {
                    multitenancy::platform_ownership_start(
                        &self.config,
                        &self.storage,
                        self.email_sender.as_ref(),
                        &session_caller,
                        &self.ctx,
                        req,
                    )
                }))
                .await
            }
            Route::PlatformOwnershipClaim => {
                let session_caller = self.authenticate_caller(req, route).await?;
                self.check_csrf_for_cookie_mutation(req, &session_caller)?;
                Box::pin(self.audit_door(route, &session_caller, req, || {
                    multitenancy::platform_ownership_claim(
                        &self.config,
                        &self.storage,
                        self.email_sender.as_ref(),
                        &session_caller,
                        &self.ctx,
                        req,
                    )
                }))
                .await
            }
            Route::TenantsList => {
                multitenancy::tenants_list(&self.storage, &caller, &self.ctx).await
            }
            Route::TenantsCreate => {
                Box::pin(self.audit_door(route, &caller, req, || {
                    multitenancy::tenants_create(&self.storage, &caller, &self.ctx, req)
                }))
                .await
            }
            Route::TenantRename => {
                Box::pin(self.audit_door(route, &caller, req, || {
                    multitenancy::tenant_rename(&self.storage, &caller, &self.ctx, req)
                }))
                .await
            }
            Route::TenantDelete => {
                Box::pin(self.audit_door(route, &caller, req, || {
                    multitenancy::tenant_delete(&self.storage, &caller, &self.ctx, req)
                }))
                .await
            }
            Route::TenantSuspend => {
                Box::pin(self.audit_door(route, &caller, req, || {
                    multitenancy::tenant_suspend(&self.storage, &caller, &self.ctx, req)
                }))
                .await
            }
            Route::TenantReactivate => {
                Box::pin(self.audit_door(route, &caller, req, || {
                    multitenancy::tenant_reactivate(&self.storage, &caller, &self.ctx, req)
                }))
                .await
            }
            Route::TenantOwner => {
                Box::pin(self.audit_door(route, &caller, req, || {
                    multitenancy::tenant_owner(&self.storage, &caller, &self.ctx, req)
                }))
                .await
            }
            Route::TenantRoles => {
                Box::pin(self.audit_door(route, &caller, req, || {
                    multitenancy::tenant_roles(&self.storage, &caller, &self.ctx, req)
                }))
                .await
            }
            Route::TenantInvitationsCreate => {
                Box::pin(self.audit_door(route, &caller, req, || {
                    multitenancy::tenant_invitations_create(
                        &self.config,
                        &self.storage,
                        self.email_sender.as_ref(),
                        &caller,
                        &self.ctx,
                        req,
                    )
                }))
                .await
            }
            Route::TenantInvitationsAccept => {
                Box::pin(self.audit_door(route, &caller, req, || {
                    multitenancy::tenant_invitations_accept(
                        &self.config,
                        &self.storage,
                        self.provider_service.as_ref(),
                        &self.ctx,
                        req,
                    )
                }))
                .await
            }
            Route::TenantInvitationsActivate => {
                Box::pin(self.audit_door(route, &caller, req, || {
                    multitenancy::tenant_invitations_activate(
                        &self.config,
                        &self.storage,
                        self.provider_service.as_ref(),
                        &self.pending_sign_in_store,
                        &self.ctx,
                        req,
                    )
                }))
                .await
            }
            Route::TenantMembersList => {
                multitenancy::tenant_members_list(&self.storage, &caller, req).await
            }
            Route::TenantAuthorize => {
                multitenancy::tenant_authorize(&self.storage, &caller, req).await
            }
            Route::TenantAppsList => {
                multitenancy::tenant_apps_list(
                    &self.config,
                    &self.storage,
                    self.email_sender.as_ref(),
                    &caller,
                    &self.ctx,
                    req,
                )
                .await
            }
            Route::TenantAppsCreate => {
                Box::pin(self.audit_door(route, &caller, req, || {
                    multitenancy::tenant_apps_create(
                        &self.config,
                        &self.storage,
                        self.email_sender.as_ref(),
                        &caller,
                        &self.ctx,
                        req,
                    )
                }))
                .await
            }
            Route::TenantAppsRead => {
                multitenancy::tenant_apps_read(
                    &self.config,
                    &self.storage,
                    self.email_sender.as_ref(),
                    &caller,
                    &self.ctx,
                    req,
                )
                .await
            }
            Route::TenantAppsUpdate => {
                Box::pin(self.audit_door(route, &caller, req, || {
                    multitenancy::tenant_apps_update(
                        &self.config,
                        &self.storage,
                        self.email_sender.as_ref(),
                        &caller,
                        &self.ctx,
                        req,
                    )
                }))
                .await
            }
            Route::TenantAppsDelete => {
                Box::pin(self.audit_door(route, &caller, req, || {
                    multitenancy::tenant_apps_delete(
                        &self.config,
                        &self.storage,
                        self.email_sender.as_ref(),
                        &caller,
                        &self.ctx,
                        req,
                    )
                }))
                .await
            }
            Route::TenantLocalRulesGet => {
                multitenancy::tenant_local_rules_get(
                    &self.config,
                    &self.storage,
                    self.email_sender.as_ref(),
                    &caller,
                    &self.ctx,
                    req,
                )
                .await
            }
            Route::TenantLocalRulesSet => {
                Box::pin(self.audit_door(route, &caller, req, || {
                    multitenancy::tenant_local_rules_set(
                        &self.config,
                        &self.storage,
                        self.email_sender.as_ref(),
                        &caller,
                        &self.ctx,
                        req,
                    )
                }))
                .await
            }
            Route::AdminDelegatedAdminsList => {
                multitenancy::delegated_admins_list(
                    &self.config,
                    &self.storage,
                    self.email_sender.as_ref(),
                    &caller,
                    &self.ctx,
                )
                .await
            }
            Route::AdminDelegatedAdminsGrant => {
                Box::pin(self.audit_door(route, &caller, req, || {
                    multitenancy::delegated_admins_grant(
                        &self.config,
                        &self.storage,
                        self.email_sender.as_ref(),
                        &caller,
                        &self.ctx,
                        req,
                    )
                }))
                .await
            }
            Route::AdminDelegatedAdminsGet => {
                multitenancy::delegated_admins_get(
                    &self.config,
                    &self.storage,
                    self.email_sender.as_ref(),
                    &caller,
                    &self.ctx,
                    req,
                )
                .await
            }
            Route::AdminDelegatedAdminsUpdate => {
                Box::pin(self.audit_door(route, &caller, req, || {
                    multitenancy::delegated_admins_update(
                        &self.config,
                        &self.storage,
                        self.email_sender.as_ref(),
                        &caller,
                        &self.ctx,
                        req,
                    )
                }))
                .await
            }
            Route::AdminDelegatedAdminsRevoke => {
                Box::pin(self.audit_door(route, &caller, req, || {
                    multitenancy::delegated_admins_revoke(
                        &self.config,
                        &self.storage,
                        self.email_sender.as_ref(),
                        &caller,
                        &self.ctx,
                        req,
                    )
                }))
                .await
            }
            Route::AdminSignInMethodsGet => {
                sign_in_policy::admin_get_sign_in_methods(&self.storage, &caller, &self.ctx).await
            }
            Route::AdminSignInMethodsPut => {
                Box::pin(self.audit_door(route, &caller, req, || {
                    sign_in_policy::admin_put_sign_in_methods(
                        &self.storage,
                        &caller,
                        &self.ctx,
                        req,
                    )
                }))
                .await
            }
            Route::TenantSignInMethodsGet => {
                sign_in_policy::tenant_get_sign_in_methods(
                    &self.config,
                    &self.storage,
                    self.email_sender.as_ref(),
                    &caller,
                    &self.ctx,
                    req,
                )
                .await
            }
            Route::TenantSignInMethodsPut => {
                Box::pin(self.audit_door(route, &caller, req, || {
                    sign_in_policy::tenant_put_sign_in_methods(
                        &self.config,
                        &self.storage,
                        self.email_sender.as_ref(),
                        &caller,
                        &self.ctx,
                        req,
                    )
                }))
                .await
            }
            Route::SignInMethodsDiscover => {
                sign_in_policy::discover_sign_in_methods(&self.storage, &self.ctx, req).await
            }
            Route::AdminListVaults => {
                vault::admin_list_vaults(&self.config, &self.storage, &caller, &self.ctx).await
            }
            Route::AdminVaultList => {
                vault::admin_list_vault(&self.config, &self.storage, &caller, &self.ctx, req).await
            }
            Route::AdminVaultWrite => {
                Box::pin(self.audit_door(route, &caller, req, || {
                    vault::admin_write_vault(&self.config, &self.storage, &caller, &self.ctx, req)
                }))
                .await
            }
            Route::AdminVaultDeleteQuery => {
                Box::pin(self.audit_door(route, &caller, req, || {
                    vault::admin_delete_vault_query(
                        &self.config,
                        &self.storage,
                        &caller,
                        &self.ctx,
                        req,
                    )
                }))
                .await
            }
            Route::AdminVaultGetKey => {
                vault::admin_get_vault_key(&self.config, &self.storage, &caller, &self.ctx, req)
                    .await
            }
            Route::AdminVaultPutKey => {
                Box::pin(self.audit_door(route, &caller, req, || {
                    vault::admin_put_vault_key(&self.config, &self.storage, &caller, &self.ctx, req)
                }))
                .await
            }
            Route::AdminVaultDeleteKey => {
                Box::pin(self.audit_door(route, &caller, req, || {
                    vault::admin_delete_vault_key(
                        &self.config,
                        &self.storage,
                        &caller,
                        &self.ctx,
                        req,
                    )
                }))
                .await
            }
            Route::AdminPutProviderConfig => {
                Box::pin(self.audit_door(route, &caller, req, || {
                    vault::admin_put_social_provider(
                        &self.config,
                        &self.storage,
                        &caller,
                        &self.ctx,
                        req,
                    )
                }))
                .await
            }
            Route::AdminDeleteProviderConfig => {
                Box::pin(self.audit_door(route, &caller, req, || {
                    vault::admin_delete_social_provider(
                        &self.config,
                        &self.storage,
                        &caller,
                        &self.ctx,
                        req,
                    )
                }))
                .await
            }
            Route::TenantVaultList => {
                vault::tenant_list_vault(
                    &self.config,
                    &self.storage,
                    self.email_sender.as_ref(),
                    &caller,
                    &self.ctx,
                    req,
                )
                .await
            }
            Route::TenantVaultWrite => {
                Box::pin(self.audit_door(route, &caller, req, || {
                    vault::tenant_write_vault(
                        &self.config,
                        &self.storage,
                        self.email_sender.as_ref(),
                        &caller,
                        &self.ctx,
                        req,
                    )
                }))
                .await
            }
            Route::TenantVaultDeleteQuery => {
                Box::pin(self.audit_door(route, &caller, req, || {
                    vault::tenant_delete_vault_query(
                        &self.config,
                        &self.storage,
                        self.email_sender.as_ref(),
                        &caller,
                        &self.ctx,
                        req,
                    )
                }))
                .await
            }
            Route::TenantVaultGetKey => {
                vault::tenant_get_vault_key(
                    &self.config,
                    &self.storage,
                    self.email_sender.as_ref(),
                    &caller,
                    &self.ctx,
                    req,
                )
                .await
            }
            Route::TenantVaultPutKey => {
                Box::pin(self.audit_door(route, &caller, req, || {
                    vault::tenant_put_vault_key(
                        &self.config,
                        &self.storage,
                        self.email_sender.as_ref(),
                        &caller,
                        &self.ctx,
                        req,
                    )
                }))
                .await
            }
            Route::TenantVaultDeleteKey => {
                Box::pin(self.audit_door(route, &caller, req, || {
                    vault::tenant_delete_vault_key(
                        &self.config,
                        &self.storage,
                        self.email_sender.as_ref(),
                        &caller,
                        &self.ctx,
                        req,
                    )
                }))
                .await
            }
            Route::TenantPutProviderConfig => {
                Box::pin(self.audit_door(route, &caller, req, || {
                    vault::tenant_put_social_provider(
                        &self.config,
                        &self.storage,
                        self.email_sender.as_ref(),
                        &caller,
                        &self.ctx,
                        req,
                    )
                }))
                .await
            }
            Route::TenantDeleteProviderConfig => {
                Box::pin(self.audit_door(route, &caller, req, || {
                    vault::tenant_delete_social_provider(
                        &self.config,
                        &self.storage,
                        self.email_sender.as_ref(),
                        &caller,
                        &self.ctx,
                        req,
                    )
                }))
                .await
            }
        }
    }
}

// -- Utilities --

fn ensure_user_active(user: &User, ctx: &Ctx) -> Result<(), IdpError> {
    if user.is_deleted() || user.is_disabled() {
        return Err(IdpError::Unauthorized(
            "Account is disabled or deleted".into(),
        ));
    }
    if user.is_locked(ctx) {
        return Err(IdpError::Locked(user.locked_until.unwrap_or(0)));
    }
    Ok(())
}

fn password_reset_key(reset_code: &str) -> String {
    let hash = crate::server::models::client::hex_sha256(reset_code);
    format!("pwreset:{hash}")
}

fn has_tos_await_code(req: &SimpleIncomingRequest) -> bool {
    let body = extract_body_text(req.body.as_ref());
    serde_json::from_str::<serde_json::Value>(&body)
        .ok()
        .and_then(|v| {
            v.get("tos_await_code")
                .and_then(serde_json::Value::as_str)
                .map(|s| !s.is_empty())
        })
        .unwrap_or(false)
}

fn credential_kind_from_claims(claims: &serde_json::Value) -> CredentialKind {
    match claims
        .get("credential_kind")
        .or_else(|| claims.get("token_kind"))
        .and_then(serde_json::Value::as_str)
    {
        Some("mcp") => CredentialKind::McpToken,
        Some("service") => CredentialKind::ServiceToken,
        Some("signed_cli") => CredentialKind::SignedCli,
        _ => CredentialKind::BearerToken,
    }
}

fn audit_resource_id(
    route: Route,
    caller: &CallerIdentity,
    req: &SimpleIncomingRequest,
) -> Option<String> {
    match route {
        Route::UpdateUser | Route::ChangePassword | Route::RevokeUser | Route::SetPassword => {
            extract_path_param(&req.request_url.url, "/auth/v1/users/")
        }
        Route::DeletePasskey | Route::RenamePasskey => {
            extract_path_param(&req.request_url.url, "/auth/v1/webauthn/")
        }
        Route::AdminUpdateProvider | Route::AdminDeleteProvider | Route::AdminSetProviderSecret => {
            extract_path_param(&req.request_url.url, "/auth/v1/admin/providers/")
        }
        Route::TenantRename
        | Route::TenantDelete
        | Route::TenantSuspend
        | Route::TenantReactivate
        | Route::TenantOwner
        | Route::TenantRoles
        | Route::TenantInvitationsCreate
        | Route::TenantInvitationsAccept
        | Route::TenantInvitationsActivate
        | Route::TenantAppsCreate
        | Route::TenantAppsUpdate
        | Route::TenantAppsDelete
        | Route::TenantLocalRulesSet => {
            extract_path_param(&req.request_url.url, "/auth/v1/tenants/")
        }
        Route::AdminDelegatedAdminsUpdate | Route::AdminDelegatedAdminsRevoke => {
            extract_path_param(&req.request_url.url, "/auth/v1/admin/delegated-admins/")
        }
        Route::TenantSignInMethodsPut
        | Route::TenantVaultWrite
        | Route::TenantVaultPutKey
        | Route::TenantVaultDeleteQuery
        | Route::TenantVaultDeleteKey
        | Route::TenantPutProviderConfig
        | Route::TenantDeleteProviderConfig => {
            extract_path_param(&req.request_url.url, "/api/auth/tenants/")
        }
        Route::AdminVaultPutKey | Route::AdminVaultDeleteKey => {
            extract_path_param(&req.request_url.url, "/api/auth/admin/vault/")
        }
        Route::AdminPutProviderConfig | Route::AdminDeleteProviderConfig => {
            extract_path_param(&req.request_url.url, "/api/auth/admin/security/providers/")
        }
        Route::Logout => caller
            .session_id
            .clone()
            .or_else(|| (!caller.subject.is_empty()).then(|| caller.subject.clone())),
        _ => (!caller.subject.is_empty()).then(|| caller.subject.clone()),
    }
}

fn truncate_error(message: &str, max_chars: usize) -> String {
    message.chars().take(max_chars).collect()
}

fn json_tenant_field(payload: &serde_json::Value) -> Option<&str> {
    payload
        .get("tenant_id")
        .or_else(|| payload.get("tenant"))
        .and_then(serde_json::Value::as_str)
}

fn extract_query(url: &str) -> Vec<(String, String)> {
    if let Some(q) = url.split('?').nth(1) {
        q.split('&')
            .filter_map(|pair| {
                let mut parts = pair.splitn(2, '=');
                let k = parts.next()?;
                let v = parts.next().unwrap_or("");
                Some((
                    urlencoding::decode(k)
                        .unwrap_or_else(|_| k.into())
                        .into_owned(),
                    urlencoding::decode(v)
                        .unwrap_or_else(|_| v.into())
                        .into_owned(),
                ))
            })
            .collect()
    } else {
        vec![]
    }
}

fn query_param<'a>(query: &'a [(String, String)], name: &str) -> Option<&'a str> {
    query
        .iter()
        .find(|(k, _)| k == name)
        .map(|(_, v)| v.as_str())
}

/// Check whether a request URL has a particular query parameter.
fn has_query_param(name: &str, req: &SimpleIncomingRequest) -> bool {
    let url = &req.request_url.url;
    extract_query(url).iter().any(|(k, _)| k == name)
}

/// The `kid` header of a JWT, or `None` when the header has none.
fn id_token_key_id(token: &str) -> Option<String> {
    use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
    let header = token.split('.').next()?;
    let bytes = URL_SAFE_NO_PAD.decode(header).ok()?;
    let value: serde_json::Value = serde_json::from_slice(&bytes).ok()?;
    value
        .get("kid")
        .and_then(serde_json::Value::as_str)
        .map(String::from)
}

/// The first GitHub email that is primary and verified, else the first
/// verified one. `None` when GitHub reports no verified address.
fn select_github_email(emails: &[crate::shared::upstream_client::GithubEmail]) -> Option<String> {
    emails
        .iter()
        .find(|e| e.primary && e.verified)
        .or_else(|| emails.iter().find(|e| e.verified))
        .map(|e| e.email.clone())
}

/// Extract the `{id}` segment from `/auth/v1/social/{id}/authorize` or `/auth/v1/social/{id}/callback`.
fn extract_social_provider_param(url: &str) -> Option<String> {
    let path = url.split('?').next().unwrap_or(url);
    let rest = path.strip_prefix("/auth/v1/social/")?;
    let id = rest.split('/').next()?;
    if id.is_empty() {
        return None;
    }
    Some(id.to_ascii_lowercase())
}

/// Check that two social provider identifiers refer to the same provider,
/// treating legacy `twitter` as an alias for `x`.
fn social_provider_ids_match(a: &str, b: &str) -> bool {
    let canonical = |raw: &str| {
        let lower = raw.trim().to_ascii_lowercase();
        if lower == "twitter" {
            "x".to_string()
        } else {
            lower
        }
    };
    canonical(a) == canonical(b)
}

/// Reject open redirects by requiring a single-slash relative path without control chars.
fn is_safe_relative_redirect(path: &str) -> bool {
    path.starts_with('/')
        && !path.starts_with("//")
        && !path.contains('\\')
        && !path.contains('\r')
        && !path.contains('\n')
}

async fn lookup_tenant_upstream_provider(
    qs: &dyn QueryStore,
    tenant_id: &str,
    id: &str,
) -> Result<Option<UpstreamProvider>, String> {
    if let Some(found) = lookup_tenant_upstream_provider_exact(qs, tenant_id, id).await? {
        return Ok(Some(found));
    }
    let alias = if id.eq_ignore_ascii_case("x") {
        Some("twitter")
    } else if id.eq_ignore_ascii_case("twitter") {
        Some("x")
    } else {
        None
    };
    if let Some(alt) = alias {
        return lookup_tenant_upstream_provider_exact(qs, tenant_id, alt).await;
    }
    Ok(None)
}

async fn lookup_tenant_upstream_provider_exact(
    qs: &dyn QueryStore,
    tenant_id: &str,
    id: &str,
) -> Result<Option<UpstreamProvider>, String> {
    let mut stream = qs
        .query(
            "SELECT provider_id, name, provider_type, client_id, authorization_url, \
             token_url, userinfo_url, discovery_url, scopes, is_active, mapping_config \
             FROM tenant_upstream_providers WHERE tenant_id = ? AND provider_id = ?",
            &[
                DataValue::Text(tenant_id.to_string()),
                DataValue::Text(id.to_string()),
            ],
        )
        .await
        .map_err(|e| e.to_string())?;

    let Some(item) = stream.next().await else {
        return Ok(None);
    };
    let row = item.map_err(|e| format!("db: {e}"))?;
    let get = |name: &str| -> Result<String, String> {
        row.get_by_name::<String>(name)
            .map_err(|e| format!("col {name}: {e}"))
    };
    let get_opt_str = |name: &str| -> Result<Option<String>, String> {
        row.get_by_name::<Option<String>>(name)
            .map_err(|e| format!("col {name}: {e}"))
    };
    let pt: String = get("provider_type")?;
    let scopes_json: String = get("scopes")?;
    let mapping_json: String = get("mapping_config")?;
    let is_active_int: i64 = row
        .get_by_name::<i64>("is_active")
        .map_err(|e| format!("col is_active: {e}"))?;

    let scopes: Vec<String> = serde_json::from_str(&scopes_json).unwrap_or_default();
    let mapping_config: ProviderMapping = serde_json::from_str(&mapping_json).unwrap_or_default();

    Ok(Some(UpstreamProvider {
        id: get("provider_id")?,
        name: get("name")?,
        provider_type: ProviderType::from_str_lenient(&pt),
        client_id: get("client_id")?,
        client_secret_ciphertext: None,
        encryption_key_id: "vault".to_string(),
        authorization_url: get_opt_str("authorization_url")?,
        token_url: get_opt_str("token_url")?,
        userinfo_url: get_opt_str("userinfo_url")?,
        discovery_url: get_opt_str("discovery_url")?,
        scopes,
        is_active: is_active_int != 0,
        mapping_config,
        created_at: 0,
        updated_at: 0,
    }))
}

/// Look up an upstream provider by slug from the `IdP` database, with
/// fallback alias lookup between `x` and legacy `twitter`.
async fn lookup_upstream_provider(
    qs: &dyn QueryStore,
    id: &str,
) -> Result<Option<UpstreamProvider>, String> {
    if let Some(found) = lookup_upstream_provider_exact(qs, id).await? {
        return Ok(Some(found));
    }
    let alias = if id.eq_ignore_ascii_case("x") {
        Some("twitter")
    } else if id.eq_ignore_ascii_case("twitter") {
        Some("x")
    } else {
        None
    };
    if let Some(alt) = alias {
        return lookup_upstream_provider_exact(qs, alt).await;
    }
    Ok(None)
}

async fn lookup_upstream_provider_exact(
    qs: &dyn QueryStore,
    id: &str,
) -> Result<Option<UpstreamProvider>, String> {
    let mut stream = qs
        .query(
            "SELECT id, name, provider_type, client_id, client_secret_ciphertext, \
         encryption_key_id, authorization_url, token_url, userinfo_url, discovery_url, \
         scopes, is_active, mapping_config, created_at, updated_at \
         FROM upstream_providers WHERE id = ?",
            &[DataValue::Text(id.to_string())],
        )
        .await
        .map_err(|e| e.to_string())?;

    match stream.next().await {
        Some(Ok(row)) => parse_provider_row(&row),
        Some(Err(e)) => Err(format!("db: {e}")),
        None => Ok(None),
    }
}

/// Decode an `UpstreamProvider` from a SELECT result row.
fn parse_provider_row(row: &SqlRow) -> Result<Option<UpstreamProvider>, String> {
    let get = |name: &str| -> Result<String, String> {
        row.get_by_name::<String>(name)
            .map_err(|e| format!("col {name}: {e}"))
    };
    let get_opt_str = |name: &str| -> Result<Option<String>, String> {
        row.get_by_name::<Option<String>>(name)
            .map_err(|e| format!("col {name}: {e}"))
    };
    let pt: String = get("provider_type")?;
    let scopes_json: String = get("scopes")?;
    let mapping_json: String = get("mapping_config")?;
    let is_active_int: i64 = row
        .get_by_name::<i64>("is_active")
        .map_err(|e| format!("col is_active: {e}"))?;
    let secret: Option<Vec<u8>> = row
        .get_by_name::<Option<Vec<u8>>>("client_secret_ciphertext")
        .map_err(|e| format!("col client_secret_ciphertext: {e}"))?;

    let scopes: Vec<String> = serde_json::from_str(&scopes_json).unwrap_or_default();
    let mapping_config: ProviderMapping = serde_json::from_str(&mapping_json).unwrap_or_default();

    Ok(Some(UpstreamProvider {
        id: get("id")?,
        name: get("name")?,
        provider_type: ProviderType::from_str_lenient(&pt),
        client_id: get("client_id")?,
        client_secret_ciphertext: secret,
        encryption_key_id: get("encryption_key_id")?,
        authorization_url: get_opt_str("authorization_url")?,
        token_url: get_opt_str("token_url")?,
        userinfo_url: get_opt_str("userinfo_url")?,
        discovery_url: get_opt_str("discovery_url")?,
        scopes,
        is_active: is_active_int != 0,
        mapping_config,
        created_at: 0,
        updated_at: 0,
    }))
}

/// The `PendingLogin` for a passkey, WebAuthn, or passwordless email login
/// (no client data).
fn passkey_pending(method: &str) -> PendingLogin {
    PendingLogin {
        auth_method: method.to_string(),
        client_id: None,
        redirect_uri: None,
        state: None,
        nonce: None,
    }
}

/// The first value of a request header, by case-insensitive name.
fn request_header(req: &SimpleIncomingRequest, name: &str) -> Option<String> {
    req.headers
        .iter()
        .find(|(k, _)| header_name_eq(k, name))
        .and_then(|(_, v)| v.first().cloned())
}

/// The value of one cookie of the request, by exact name.
fn request_cookie(req: &SimpleIncomingRequest, name: &str) -> Option<String> {
    req.headers
        .iter()
        .filter(|(k, _)| header_name_eq(k, "cookie"))
        .flat_map(|(_, values)| values.iter())
        .flat_map(|line| line.split(';'))
        .filter_map(|pair| pair.trim().split_once('='))
        .find(|(n, _)| *n == name)
        .map(|(_, v)| v.to_string())
}

fn extract_body_text(body: Option<&SendSafeBody>) -> String {
    match body {
        Some(SendSafeBody::Text(t)) => t.clone(),
        Some(SendSafeBody::Bytes(b)) => String::from_utf8_lossy(b).to_string(),
        _ => String::new(),
    }
}

/// Compare a header against `name`, case-insensitively, using the header's
/// canonical name rather than its `Debug` form.
#[must_use]
pub fn header_name_eq(header: &foundation_netio::shared::http::SimpleHeader, name: &str) -> bool {
    // `Display` renders known variants as canonical lowercase (hyphens), and
    // `Custom` as its exact value; both compare correctly case-insensitively.
    header.to_string().eq_ignore_ascii_case(name)
}

fn parse_form_urlencoded(body: &str) -> std::collections::HashMap<String, String> {
    let mut map = std::collections::HashMap::new();
    for pair in body.split('&') {
        if let Some((key, value)) = pair.split_once('=') {
            let decoded = urlencoding::decode(value).unwrap_or_else(|_| value.into());
            map.insert(key.to_string(), decoded.into_owned());
        }
    }
    map
}

/// Extract the last path segment after a prefix (e.g. "/auth/v1/users/" → `user_id`).
fn extract_path_param(url: &str, prefix: &str) -> Option<String> {
    let path = url.split('?').next().unwrap_or(url);
    path.strip_prefix(prefix).map(|s| {
        // Take only the first segment (before next '/')
        s.split('/').next().unwrap_or(s).to_string()
    })
}
