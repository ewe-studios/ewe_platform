//! Auth middleware and guards — request authentication helpers.
//!
//! WHY: Downstream code needs to verify auth status before handling requests.
//!
//! WHAT: `AuthGuard` for checking valid tokens, `require_auth` and
//! `optional_auth` helpers.
//! HOW: Synchronous token validation via `AuthToken`. No framework-specific
//! middleware — provides composable guard functions instead.

use std::collections::HashMap;
use std::sync::{Arc, RwLock};

use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use foundation_context::Ctx;

use crate::shared::auth_token::AuthToken;
use crate::shared::secevent::{SecurityEventKind, SecurityEventToken};

/// Request context carrying authentication info.
#[derive(Debug, Clone)]
pub struct AuthContext {
    /// Authenticated token if available.
    pub token: Option<AuthToken>,
    /// Request path.
    pub path: String,
    /// Client IP address.
    pub ip_address: Option<String>,
    /// User agent string.
    pub user_agent: Option<String>,
    /// Principal identifier (from JWT sub, session `user_id`).
    pub sub: Option<String>,
    /// RBAC roles from the credential.
    pub roles: Vec<String>,
    /// Token issue timestamp in Unix epoch seconds, if known.
    pub issued_at: Option<i64>,
    /// Unique token identifier (`jti`), if known.
    pub jti: Option<String>,
}

impl AuthContext {
    /// Create a new auth context (unauthenticated).
    #[must_use]
    pub fn new(path: String, ip_address: Option<String>, user_agent: Option<String>) -> Self {
        Self {
            token: None,
            path,
            ip_address,
            user_agent,
            sub: None,
            roles: Vec::new(),
            issued_at: None,
            jti: None,
        }
    }

    /// Set the authenticated token.
    #[must_use]
    pub fn with_token(mut self, token: AuthToken) -> Self {
        self.token = Some(token);
        self
    }

    /// Set the principal subject identifier.
    #[must_use]
    pub fn with_sub(mut self, sub: impl Into<String>) -> Self {
        self.sub = Some(sub.into());
        self
    }

    /// Set the credential issue timestamp in Unix epoch seconds.
    #[must_use]
    pub fn with_issued_at(mut self, issued_at: i64) -> Self {
        self.issued_at = Some(issued_at);
        self
    }

    /// Set the credential identifier (`jti`).
    #[must_use]
    pub fn with_jti(mut self, jti: impl Into<String>) -> Self {
        self.jti = Some(jti.into());
        self
    }

    /// Whether the request is authenticated.
    #[must_use]
    pub fn is_authenticated(&self, ctx: &Ctx) -> bool {
        self.token.as_ref().is_some_and(|t| !t.is_expired(ctx))
    }
}

/// Result of an auth guard check.
#[derive(Debug)]
pub enum GuardResult {
    /// Request is authenticated — proceed.
    Authorized(Box<AuthContext>),
    /// Request lacks valid credentials — return 401.
    Unauthorized,
    /// Token is expired — return 401 with refresh hint.
    TokenExpired,
    /// Token or subject was revoked — return 401.
    Revoked,
}

/// Synchronous revocation checker for access guards.
pub trait RevocationChecker: Send + Sync {
    /// Return `true` when the subject or token issued at `iat` is revoked.
    fn is_revoked(&self, sub: &str, iat: i64, jti: Option<&str>) -> bool;
}

/// Asynchronous revocation checker for access guards.
#[cfg_attr(target_family = "wasm", async_trait::async_trait(?Send))]
#[cfg_attr(not(target_family = "wasm"), async_trait::async_trait)]
pub trait AsyncRevocationChecker: Send + Sync {
    /// Return `true` when the subject or token issued at `iat` is revoked.
    async fn is_revoked(&self, sub: &str, iat: i64, jti: Option<&str>) -> bool;
}

/// In-memory revocation list updated from verified RFC 8417 SETs.
///
/// Tracks the latest revocation timestamp per subject. Any credential issued
/// at or before that timestamp is rejected.
#[derive(Debug, Default, Clone)]
pub struct InMemoryRevocationList {
    revoked_subjects: Arc<RwLock<HashMap<String, u64>>>,
}

impl InMemoryRevocationList {
    /// Create an empty revocation list.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Record a subject revocation effective for tokens issued at or before `iat`.
    pub fn revoke_subject_at(&self, sub: impl Into<String>, iat: u64) {
        if let Ok(mut map) = self.revoked_subjects.write() {
            let sub = sub.into();
            map.entry(sub)
                .and_modify(|existing| *existing = (*existing).max(iat))
                .or_insert(iat);
        }
    }

    /// Apply a verified [`SecurityEventToken`] to this revocation list.
    ///
    /// Handles `account-disabled`, `account-purged`, and `account-enabled`
    /// events when `sub_id` is present.
    pub fn ingest_security_event(&self, event: &SecurityEventToken) {
        let Some(sub) = event.subject_sub() else {
            return;
        };
        let Ok(mut map) = self.revoked_subjects.write() else {
            return;
        };
        for kind in event.event_kinds() {
            match kind {
                SecurityEventKind::AccountDisabled | SecurityEventKind::AccountPurged => {
                    map.entry(sub.to_string())
                        .and_modify(|existing| *existing = (*existing).max(event.iat))
                        .or_insert(event.iat);
                }
                SecurityEventKind::AccountEnabled => {
                    if let Some(revoked_at) = map.get(sub).copied() {
                        if event.iat > revoked_at {
                            map.remove(sub);
                        }
                    }
                }
                SecurityEventKind::IdentifierChanged { .. }
                | SecurityEventKind::IdentityMerged { .. } => {}
            }
        }
    }

    fn check_revoked(&self, sub: &str, iat: i64) -> bool {
        let Ok(map) = self.revoked_subjects.read() else {
            // Fail closed if the lock is poisoned.
            return true;
        };
        let Some(revoked_at) = map.get(sub).copied() else {
            return false;
        };
        if iat < 0 {
            return true;
        }
        let issued = u64::try_from(iat).unwrap_or(0);
        issued <= revoked_at
    }
}

impl RevocationChecker for InMemoryRevocationList {
    fn is_revoked(&self, sub: &str, iat: i64, _jti: Option<&str>) -> bool {
        self.check_revoked(sub, iat)
    }
}

#[cfg_attr(target_family = "wasm", async_trait::async_trait(?Send))]
#[cfg_attr(not(target_family = "wasm"), async_trait::async_trait)]
impl AsyncRevocationChecker for InMemoryRevocationList {
    async fn is_revoked(&self, sub: &str, iat: i64, _jti: Option<&str>) -> bool {
        self.check_revoked(sub, iat)
    }
}

fn token_metadata(auth: &AuthContext) -> (Option<String>, i64, Option<String>) {
    let mut sub = auth.sub.clone();
    let mut iat = auth.issued_at;
    let mut jti = auth.jti.clone();

    if let Some(AuthToken::Jwt { token, .. }) = auth.token.as_ref() {
        if let Some(payload) = token.expose().split('.').nth(1) {
            if let Ok(bytes) = URL_SAFE_NO_PAD.decode(payload) {
                if let Ok(json) = serde_json::from_slice::<serde_json::Value>(&bytes) {
                    if sub.is_none() {
                        sub = json.get("sub").and_then(|v| v.as_str()).map(String::from);
                    }
                    if iat.is_none() {
                        iat = json.get("iat").and_then(serde_json::Value::as_i64);
                    }
                    if jti.is_none() {
                        jti = json.get("jti").and_then(|v| v.as_str()).map(String::from);
                    }
                }
            }
        }
    }

    // Unknown issue time fails closed against any subject revocation entry.
    (sub, iat.unwrap_or(0), jti)
}

/// Require valid authentication for a request.
///
/// Returns `GuardResult::Authorized` if the token is present and not expired,
/// `GuardResult::TokenExpired` if the token exists but is expired, or
/// `GuardResult::Unauthorized` if no token is present.
#[must_use]
pub fn require_auth(auth: AuthContext, ctx: &Ctx) -> GuardResult {
    match auth.token {
        Some(ref token) => {
            if token.is_expired(ctx) {
                GuardResult::TokenExpired
            } else {
                GuardResult::Authorized(Box::new(auth))
            }
        }
        None => GuardResult::Unauthorized,
    }
}

/// Require valid, non-revoked authentication using a synchronous checker.
#[must_use]
pub fn require_auth_with_revocation(
    auth: AuthContext,
    ctx: &Ctx,
    checker: &dyn RevocationChecker,
) -> GuardResult {
    let guard_result = require_auth(auth, ctx);
    match guard_result {
        GuardResult::Authorized(auth) => {
            let (sub, iat, jti) = token_metadata(&auth);
            if let Some(subject) = sub.as_deref() {
                if checker.is_revoked(subject, iat, jti.as_deref()) {
                    return GuardResult::Revoked;
                }
            }
            GuardResult::Authorized(auth)
        }
        other => other,
    }
}

/// Require valid, non-revoked authentication using an asynchronous checker.
pub async fn require_auth_async(
    auth: AuthContext,
    ctx: &Ctx,
    checker: &dyn AsyncRevocationChecker,
) -> GuardResult {
    let guard_result = require_auth(auth, ctx);
    match guard_result {
        GuardResult::Authorized(auth) => {
            let (sub, iat, jti) = token_metadata(&auth);
            if let Some(subject) = sub.as_deref() {
                if checker.is_revoked(subject, iat, jti.as_deref()).await {
                    return GuardResult::Revoked;
                }
            }
            GuardResult::Authorized(auth)
        }
        other => other,
    }
}

/// Optional authentication — proceeds whether or not the request is authenticated.
///
/// Useful for endpoints that work differently for authenticated vs anonymous users.
#[must_use]
pub fn optional_auth(mut auth: AuthContext, ctx: &Ctx) -> GuardResult {
    if let Some(ref token) = auth.token {
        if token.is_expired(ctx) {
            auth.token = None;
        }
    }
    GuardResult::Authorized(Box::new(auth))
}

/// Check whether a session cookie is present and extract the token value.
///
/// Returns the session token string if the cookie is found.
#[must_use]
pub fn extract_session_token(cookies: &[&str], cookie_name: &str) -> Option<String> {
    for cookie in cookies {
        if let Some(start) = cookie.find(&format!("{cookie_name}=")) {
            let rest = &cookie[start + cookie_name.len() + 1..];
            if let Some(end) = rest.find(';') {
                return Some(rest[..end].to_string());
            }
            return Some(rest.to_string());
        }
    }
    None
}

/// Check whether a bearer token is present in the Authorization header.
///
/// Returns the token value (without the "Bearer " prefix) if found.
/// Per RFC 9110, the scheme matching is case-insensitive. The token must be
/// visible ASCII; see [`crate::Secret::from_bearer`].
#[must_use]
pub fn extract_bearer_token(auth_header: Option<&str>) -> Option<String> {
    crate::server_credential::extract_bearer_token(auth_header)
}

/// Validate that a token has one of the required scopes.
///
/// Returns `true` if the token's scope matches any of the required scopes,
/// or if no scopes are required (empty `required` slice).
#[must_use]
pub fn has_scope(ctx: &AuthContext, required: &[&str]) -> bool {
    if required.is_empty() {
        return true;
    }

    let Some(token) = &ctx.token else {
        return false;
    };

    let token_scope = match token {
        AuthToken::OAuth { scope, .. } => scope.as_deref(),
        _ => None,
    };

    let Some(scope_str) = token_scope else {
        return false;
    };

    let scopes: Vec<&str> = scope_str.split_whitespace().collect();
    required.iter().any(|r| scopes.contains(r))
}
