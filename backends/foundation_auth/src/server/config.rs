//! `IdP` server configuration.

use std::time::Duration;

use foundation_context::env::EnvError;
use foundation_context::Ctx;

use crate::shared::jwt::JwtSigningKey;

// One public flag per password rule; grouping them would change the config API.
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Clone)]
pub struct PasswordPolicy {
    pub min_length: usize,
    pub require_uppercase: bool,
    pub require_lowercase: bool,
    pub require_number: bool,
    pub require_special: bool,
    pub max_failed_attempts: u32,
    pub lockout_duration: Duration,
}

impl Default for PasswordPolicy {
    fn default() -> Self {
        Self {
            min_length: 12,
            require_uppercase: true,
            require_lowercase: true,
            require_number: true,
            require_special: true,
            max_failed_attempts: 5,
            lockout_duration: Duration::from_mins(15),
        }
    }
}

/// Keys that encrypt TOTP secrets at rest (ChaCha20-Poly1305, 256-bit keys).
///
/// The keys come from the `IdP` configuration (for example from an environment
/// variable or a secret store read by the application); they are never in the
/// code. Each stored ciphertext carries the id of the key that made it, so you
/// can rotate: make the new key the active one with
/// [`TotpKeyRing::with_active`] and keep the old one with
/// [`TotpKeyRing::with_retired`] until every secret is re-enrolled.
///
/// With no active key, TOTP enrollment is off and fails closed.
#[derive(Clone, Default)]
pub struct TotpKeyRing {
    active: Option<String>,
    keys: std::collections::HashMap<String, zeroize::Zeroizing<[u8; 32]>>,
}

impl TotpKeyRing {
    /// A ring with one active key.
    #[must_use]
    pub fn new(key_id: impl Into<String>, key: [u8; 32]) -> Self {
        Self::default().with_active(key_id, key)
    }

    /// Add a key and make it the one new secrets are encrypted with.
    #[must_use]
    pub fn with_active(mut self, key_id: impl Into<String>, key: [u8; 32]) -> Self {
        let id = key_id.into();
        self.keys.insert(id.clone(), zeroize::Zeroizing::new(key));
        self.active = Some(id);
        self
    }

    /// Add a key that can only decrypt (an earlier active key).
    #[must_use]
    pub fn with_retired(mut self, key_id: impl Into<String>, key: [u8; 32]) -> Self {
        self.keys
            .insert(key_id.into(), zeroize::Zeroizing::new(key));
        self
    }

    /// The id and bytes of the key new secrets are encrypted with, if any.
    #[must_use]
    pub fn active(&self) -> Option<(&str, &[u8; 32])> {
        let id = self.active.as_deref()?;
        self.keys.get(id).map(|k| (id, &**k))
    }

    /// The key with this id (active or retired), if the ring holds it.
    #[must_use]
    pub fn get(&self, key_id: &str) -> Option<&[u8; 32]> {
        self.keys.get(key_id).map(|k| &**k)
    }
}

impl core::fmt::Debug for TotpKeyRing {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let mut ids: Vec<&String> = self.keys.keys().collect();
        ids.sort();
        f.debug_struct("TotpKeyRing")
            .field("active", &self.active)
            .field("key_ids", &ids)
            .finish_non_exhaustive()
    }
}

// One public flag per setting; grouping them would change the config API.
#[allow(clippy::struct_excessive_bools)]
pub struct IdpConfig {
    pub issuer_url: String,
    pub signing_key: JwtSigningKey,
    pub access_token_ttl: Duration,
    pub refresh_token_ttl: Duration,
    pub session_ttl: Duration,
    pub auth_code_ttl: Duration,
    pub device_code_ttl: Duration,
    pub device_code_interval: u32,
    pub require_pkce: bool,
    pub password_policy: PasswordPolicy,
    /// Largest request body the `IdP` endpoints read, in bytes. `IdP` requests
    /// are small forms and JSON documents that must be parsed whole; anything
    /// larger is rejected with 413 before more of it is read. Default 1 MiB,
    /// nginx's `client_max_body_size` default.
    pub max_request_body_bytes: usize,
    /// Development mode. Default `false`. When `true`, the `IdP` serves
    /// `POST /auth/v1/dev/register`, a registration route without the
    /// proof-of-work step. Never turn it on in production.
    pub dev_mode: bool,
    /// How long a `ToS` code (from a `206 tos_required` login answer) stays
    /// valid. Default 10 minutes, the same as an authorization code
    /// ([`auth_code_ttl`](Self::auth_code_ttl)).
    pub tos_code_ttl: Duration,
    /// How long an MFA challenge (from a `200 mfa_required` login answer) stays
    /// valid. Default 5 minutes, the period of a typical one-time-code prompt.
    pub mfa_challenge_ttl: Duration,
    /// Keys that encrypt TOTP secrets at rest (see [`TotpKeyRing`]). Default:
    /// empty, which turns TOTP enrollment off.
    pub totp_keys: TotpKeyRing,
    /// Keys that encrypt write-only vault secrets at rest (see [`TotpKeyRing`]).
    /// Default: empty, which turns vault writes and decryption off (fail closed).
    pub vault_keys: TotpKeyRing,
    /// Mark the session cookies `Secure` (sent over HTTPS only). Default
    /// `true`. Turn it off only for local development over plain HTTP.
    pub secure_cookies: bool,
    /// How long a started TOTP enrollment waits for its first code. Default
    /// 5 minutes. A new start replaces the pending enrollment.
    pub totp_enrollment_ttl: Duration,
    /// The hash new TOTP secrets use. Default SHA-1 (RFC 6238, and the only
    /// one most authenticator apps support). A stored secret keeps the hash it
    /// was enrolled with.
    pub totp_algorithm: crate::shared::two_factor::TotpAlgorithm,
    /// How often the server deletes expired short-lived entries (`ToS` codes,
    /// MFA challenges, `PoW` challenges) from the cache; see
    /// `IdpServer::start_sweeper`. Default 5 minutes.
    pub sweep_interval: Duration,
    /// Accept a cache whose `take` is not atomic (for example Workers KV).
    /// Default `false`: `IdpServer::try_new` refuses such a cache, because a
    /// `ToS` code or MFA challenge in it could be used twice by two requests at
    /// the same time. Use D1 or a Durable Object for single-use data instead;
    /// turn this on only if you accept that risk.
    pub allow_non_atomic_cache: bool,
    /// The page where a user accepts the Terms of Service during a social
    /// login. When a social login ends with an unaccepted `ToS`, the callback
    /// answers `302` to this URL with `#tos_await_code=...&tos_version=...` in
    /// the fragment (a fragment is never sent to a server or logged). The page
    /// posts the code to `POST /auth/v1/tos/accept`. With `None` (default) the
    /// callback answers `206` with the JSON body instead, which suits an API
    /// client, not a browser.
    pub tos_page_url: Option<String>,
    /// The key that signs session tokens (at least 32 bytes). The default is
    /// random per `IdpConfig`, so sessions in a persistent store stop being valid
    /// when the process restarts: **set a stable key from your secret store**
    /// ([`with_session_key`](Self::with_session_key)) for sessions that survive
    /// a restart or that several instances share.
    pub session_key: Vec<u8>,
    /// Require a pending audit record before mutating routes execute.
    /// Default `true` (fail closed with HTTP `503` when audit storage fails).
    pub audit_required: bool,
    /// Maximum number of characters stored for a failed mutation error message
    /// in the audit log. Default `512`.
    pub max_audit_error_chars: usize,
    /// Normalized lowercase email addresses of bootstrap administrators.
    /// These accounts always hold admin privilege and cannot be revoked.
    pub bootstrap_admin_emails: Vec<String>,
    /// Explicit allowed origins for Cross-Site Request Forgery (CSRF) checks
    /// on cookie-authenticated mutations. When empty, the origin of
    /// [`issuer_url`](Self::issuer_url) is used.
    pub allowed_origins: Vec<String>,
    /// Reject cookie-authenticated `POST`, `PUT`, and `DELETE` requests that
    /// omit both `Origin` and `Sec-Fetch-Site`. Default `false` so existing
    /// non-browser API clients remain compatible while any mismatched `Origin`,
    /// `Referer`, or `Sec-Fetch-Site` is always rejected.
    pub strict_csrf_headers: bool,
    /// Lifetime of a password reset code. Default 15 minutes.
    pub password_reset_ttl: Duration,
    /// Lifetime of a pending upstream social login session. Default 10 minutes.
    pub social_auth_ttl: Duration,
    /// Sender email address for transactional authentication messages.
    /// When `None`, the server uses `noreply@<issuer-host>`.
    pub email_from: Option<String>,
    /// Lifetime of a magic link token in seconds. Default `900` (15 minutes).
    pub magic_link_ttl_seconds: u64,
    /// Base Uniform Resource Locator (URL) for magic links.
    /// When `None`, the server uses [`issuer_url`](Self::issuer_url).
    pub magic_link_base_url: Option<String>,
    /// Lifetime of an email one-time password (OTP) in seconds.
    /// Default `600` (10 minutes).
    pub email_otp_ttl_seconds: u64,
    /// Maximum failed verification attempts allowed for one email OTP.
    /// Default `5`.
    pub email_otp_max_attempts: u32,
    /// Number of decimal digits in each generated email OTP. Default `6`.
    pub email_otp_length: u32,
    /// Startup-only secret that authorizes first-time platform owner setup.
    /// Never persisted in SQL storage.
    pub platform_setup_secret: Option<String>,
    /// Configured owner email address that receives the platform setup mailbox proof.
    pub platform_owner_email: Option<String>,
    /// Lifetime of a platform ownership mailbox proof token in seconds.
    /// Default `900` (15 minutes).
    pub ownership_proof_ttl_seconds: u64,
    /// Lifetime of a pending tenant invitation in seconds.
    /// Default `86400` (24 hours).
    pub tenant_invitation_ttl_seconds: u64,
}

/// Default for [`IdpConfig::max_request_body_bytes`]: 1 MiB (nginx's
/// `client_max_body_size` default).
pub const DEFAULT_MAX_REQUEST_BODY_BYTES: usize = 1024 * 1024;

/// Default maximum error length recorded in audit logs.
pub const DEFAULT_MAX_AUDIT_ERROR_CHARS: usize = 512;

/// Default lifetime of a magic link token in seconds (15 minutes).
pub const DEFAULT_MAGIC_LINK_TTL_SECONDS: u64 = 900;

/// Default lifetime of an email one-time password (OTP) in seconds (10 minutes).
pub const DEFAULT_EMAIL_OTP_TTL_SECONDS: u64 = 600;

/// Default maximum failed verification attempts for an email OTP.
pub const DEFAULT_EMAIL_OTP_MAX_ATTEMPTS: u32 = 5;

/// Default decimal digit length for an email OTP.
pub const DEFAULT_EMAIL_OTP_LENGTH: u32 = 6;

/// Normalize an HTTP or HTTPS origin string to `scheme://host[:port]`.
///
/// Strips paths, queries, fragments, and default ports (`:80` for `http`,
/// `:443` for `https`). Returns `None` for malformed values.
#[must_use]
pub fn normalize_origin(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.chars().any(char::is_whitespace) {
        return None;
    }
    let (scheme_raw, rest) = trimmed.split_once("://")?;
    let scheme = scheme_raw.to_ascii_lowercase();
    if scheme != "http" && scheme != "https" {
        return None;
    }
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    if authority.is_empty() || authority.contains('@') {
        return None;
    }
    let authority_lower = authority.to_ascii_lowercase();
    let stripped = match (scheme.as_str(), authority_lower.rsplit_once(':')) {
        ("http", Some((host, "80"))) | ("https", Some((host, "443"))) if !host.is_empty() => {
            host.to_string()
        }
        _ => authority_lower,
    };
    Some(format!("{scheme}://{stripped}"))
}

impl IdpConfig {
    /// A configuration with a random session key from `ctx`.
    ///
    /// # Errors
    /// [`EnvError`] when the context holds no effect environment or the
    /// entropy source fails.
    pub fn new(issuer_url: String, ctx: &Ctx) -> Result<Self, EnvError> {
        let env = ctx.require_env()?;
        let mut session_key = vec![0u8; 32];
        env.entropy()
            .fill(&mut session_key)
            .map_err(|error| EnvError::source(&error))?;
        Ok(Self {
            issuer_url,
            signing_key: JwtSigningKey::generate_ed25519(),
            access_token_ttl: Duration::from_mins(15),
            refresh_token_ttl: Duration::from_hours(168),
            session_ttl: Duration::from_secs(28_800),
            auth_code_ttl: Duration::from_secs(600),
            device_code_ttl: Duration::from_secs(600),
            device_code_interval: 5,
            require_pkce: true,
            password_policy: PasswordPolicy::default(),
            max_request_body_bytes: DEFAULT_MAX_REQUEST_BODY_BYTES,
            dev_mode: false,
            tos_code_ttl: Duration::from_secs(600),
            mfa_challenge_ttl: Duration::from_secs(300),
            totp_keys: TotpKeyRing::default(),
            vault_keys: TotpKeyRing::default(),
            secure_cookies: true,
            totp_enrollment_ttl: Duration::from_secs(300),
            totp_algorithm: crate::shared::two_factor::TotpAlgorithm::default(),
            sweep_interval: Duration::from_secs(300),
            allow_non_atomic_cache: false,
            tos_page_url: None,
            session_key,
            audit_required: true,
            max_audit_error_chars: DEFAULT_MAX_AUDIT_ERROR_CHARS,
            bootstrap_admin_emails: Vec::new(),
            allowed_origins: Vec::new(),
            strict_csrf_headers: false,
            password_reset_ttl: Duration::from_mins(15),
            social_auth_ttl: Duration::from_secs(600),
            email_from: None,
            magic_link_ttl_seconds: DEFAULT_MAGIC_LINK_TTL_SECONDS,
            magic_link_base_url: None,
            email_otp_ttl_seconds: DEFAULT_EMAIL_OTP_TTL_SECONDS,
            email_otp_max_attempts: DEFAULT_EMAIL_OTP_MAX_ATTEMPTS,
            email_otp_length: DEFAULT_EMAIL_OTP_LENGTH,
            platform_setup_secret: None,
            platform_owner_email: None,
            ownership_proof_ttl_seconds: crate::ownership::DEFAULT_OWNERSHIP_PROOF_TTL_SECONDS,
            tenant_invitation_ttl_seconds:
                crate::manage_company_members::DEFAULT_INVITATION_TTL_SECONDS,
        })
    }

    #[must_use]
    pub fn with_signing_key(mut self, key: JwtSigningKey) -> Self {
        self.signing_key = key;
        self
    }

    #[must_use]
    pub fn with_access_token_ttl(mut self, ttl: Duration) -> Self {
        self.access_token_ttl = ttl;
        self
    }

    #[must_use]
    pub fn with_refresh_token_ttl(mut self, ttl: Duration) -> Self {
        self.refresh_token_ttl = ttl;
        self
    }

    #[must_use]
    pub fn with_session_ttl(mut self, ttl: Duration) -> Self {
        self.session_ttl = ttl;
        self
    }

    #[must_use]
    pub fn with_require_pkce(mut self, require: bool) -> Self {
        self.require_pkce = require;
        self
    }

    #[must_use]
    pub fn with_password_policy(mut self, policy: PasswordPolicy) -> Self {
        self.password_policy = policy;
        self
    }

    /// Turn development mode on or off (see [`dev_mode`](Self::dev_mode)).
    #[must_use]
    pub fn with_dev_mode(mut self, dev_mode: bool) -> Self {
        self.dev_mode = dev_mode;
        self
    }

    /// Set the life of a `ToS` code (see [`tos_code_ttl`](Self::tos_code_ttl)).
    #[must_use]
    pub fn with_tos_code_ttl(mut self, ttl: Duration) -> Self {
        self.tos_code_ttl = ttl;
        self
    }

    /// Turn the `Secure` flag of the session cookies on or off (see
    /// [`secure_cookies`](Self::secure_cookies)). Off is for local
    /// development over plain HTTP only.
    #[must_use]
    pub fn with_secure_cookies(mut self, secure: bool) -> Self {
        self.secure_cookies = secure;
        self
    }

    /// Set the key that signs session tokens (see
    /// [`session_key`](Self::session_key)); at least 32 bytes.
    #[must_use]
    pub fn with_session_key(mut self, key: impl Into<Vec<u8>>) -> Self {
        self.session_key = key.into();
        self
    }

    /// Set the page for the `ToS` step of a social login (see
    /// [`tos_page_url`](Self::tos_page_url)).
    #[must_use]
    pub fn with_tos_page_url(mut self, url: impl Into<String>) -> Self {
        self.tos_page_url = Some(url.into());
        self
    }

    /// Accept a cache whose `take` is not atomic (see
    /// [`allow_non_atomic_cache`](Self::allow_non_atomic_cache)).
    #[must_use]
    pub fn with_allow_non_atomic_cache(mut self, allow: bool) -> Self {
        self.allow_non_atomic_cache = allow;
        self
    }

    /// Set how often expired cache entries are deleted (see
    /// [`sweep_interval`](Self::sweep_interval)).
    #[must_use]
    pub fn with_sweep_interval(mut self, interval: Duration) -> Self {
        self.sweep_interval = interval;
        self
    }

    /// Set the hash new TOTP secrets use (see
    /// [`totp_algorithm`](Self::totp_algorithm)).
    #[must_use]
    pub fn with_totp_algorithm(
        mut self,
        algorithm: crate::shared::two_factor::TotpAlgorithm,
    ) -> Self {
        self.totp_algorithm = algorithm;
        self
    }

    /// Set how long a started TOTP enrollment waits for its first code (see
    /// [`totp_enrollment_ttl`](Self::totp_enrollment_ttl)).
    #[must_use]
    pub fn with_totp_enrollment_ttl(mut self, ttl: Duration) -> Self {
        self.totp_enrollment_ttl = ttl;
        self
    }

    /// Set the keys that encrypt TOTP secrets (see [`TotpKeyRing`]).
    #[must_use]
    pub fn with_totp_keys(mut self, keys: TotpKeyRing) -> Self {
        self.totp_keys = keys;
        self
    }

    /// Set the keys that encrypt write-only vault secrets (see [`TotpKeyRing`]).
    #[must_use]
    pub fn with_vault_keys(mut self, keys: TotpKeyRing) -> Self {
        self.vault_keys = keys;
        self
    }

    /// Set the life of an MFA challenge (see
    /// [`mfa_challenge_ttl`](Self::mfa_challenge_ttl)).
    #[must_use]
    pub fn with_mfa_challenge_ttl(mut self, ttl: Duration) -> Self {
        self.mfa_challenge_ttl = ttl;
        self
    }

    /// Set the largest request body the `IdP` endpoints read (see
    /// [`max_request_body_bytes`](Self::max_request_body_bytes)).
    #[must_use]
    pub fn with_max_request_body_bytes(mut self, bytes: usize) -> Self {
        self.max_request_body_bytes = bytes;
        self
    }

    /// Enable or disable fail-closed audit logging before mutations.
    #[must_use]
    pub fn with_audit_required(mut self, required: bool) -> Self {
        self.audit_required = required;
        self
    }

    /// Set the maximum characters stored for a mutation error in audit logs.
    #[must_use]
    pub fn with_max_audit_error_chars(mut self, max_chars: usize) -> Self {
        self.max_audit_error_chars = max_chars;
        self
    }

    /// Set normalized lowercase bootstrap administrator email addresses.
    #[must_use]
    pub fn with_bootstrap_admin_emails<I, S>(mut self, emails: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.bootstrap_admin_emails = emails
            .into_iter()
            .map(|e| e.into().trim().to_ascii_lowercase())
            .filter(|e| !e.is_empty())
            .collect();
        self
    }

    /// Return `true` when `email` matches a configured bootstrap administrator.
    #[must_use]
    pub fn is_bootstrap_admin(&self, email: &str) -> bool {
        let normalized = email.trim().to_ascii_lowercase();
        self.bootstrap_admin_emails
            .iter()
            .any(|admin| admin == &normalized)
    }

    /// Set explicit allowed origins for same-origin CSRF checks.
    #[must_use]
    pub fn with_allowed_origins<I, S>(mut self, origins: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.allowed_origins = origins
            .into_iter()
            .filter_map(|origin| normalize_origin(&origin.into()))
            .collect();
        self
    }

    /// Return allowed origins, defaulting to the normalized `issuer_url` origin.
    #[must_use]
    pub fn effective_allowed_origins(&self) -> Vec<String> {
        if !self.allowed_origins.is_empty() {
            return self.allowed_origins.clone();
        }
        normalize_origin(&self.issuer_url).into_iter().collect()
    }

    /// Require `Origin` or `Sec-Fetch-Site` on cookie-authenticated mutations.
    #[must_use]
    pub fn with_strict_csrf_headers(mut self, strict: bool) -> Self {
        self.strict_csrf_headers = strict;
        self
    }

    /// Set the lifetime of password reset codes.
    #[must_use]
    pub fn with_password_reset_ttl(mut self, ttl: Duration) -> Self {
        self.password_reset_ttl = ttl;
        self
    }

    /// Set the lifetime of pending social login sessions.
    #[must_use]
    pub fn with_social_auth_ttl(mut self, ttl: Duration) -> Self {
        self.social_auth_ttl = ttl;
        self
    }

    /// Set the sender address for transactional authentication emails.
    #[must_use]
    pub fn with_email_from(mut self, email_from: impl Into<String>) -> Self {
        self.email_from = Some(email_from.into());
        self
    }

    /// Set the magic link lifetime in seconds.
    #[must_use]
    pub fn with_magic_link_ttl_seconds(mut self, seconds: u64) -> Self {
        self.magic_link_ttl_seconds = seconds;
        self
    }

    /// Set the base URL used to build magic links.
    #[must_use]
    pub fn with_magic_link_base_url(mut self, base_url: impl Into<String>) -> Self {
        self.magic_link_base_url = Some(base_url.into());
        self
    }

    /// Set the email one-time password (OTP) lifetime in seconds.
    #[must_use]
    pub fn with_email_otp_ttl_seconds(mut self, seconds: u64) -> Self {
        self.email_otp_ttl_seconds = seconds;
        self
    }

    /// Set the maximum failed verification attempts for one email OTP.
    #[must_use]
    pub fn with_email_otp_max_attempts(mut self, max_attempts: u32) -> Self {
        self.email_otp_max_attempts = max_attempts;
        self
    }

    /// Set the decimal digit length for generated email OTP codes.
    #[must_use]
    pub fn with_email_otp_length(mut self, length: u32) -> Self {
        self.email_otp_length = length;
        self
    }

    /// Set the startup-only secret for first-time platform owner setup.
    #[must_use]
    pub fn with_platform_setup_secret(mut self, secret: impl Into<String>) -> Self {
        self.platform_setup_secret = Some(secret.into());
        self
    }

    /// Set the configured owner email address for first-time platform setup.
    #[must_use]
    pub fn with_platform_owner_email(mut self, email: impl Into<String>) -> Self {
        self.platform_owner_email = Some(email.into().trim().to_ascii_lowercase());
        self
    }

    /// Set the lifetime of platform ownership mailbox proof tokens in seconds.
    #[must_use]
    pub fn with_ownership_proof_ttl_seconds(mut self, seconds: u64) -> Self {
        self.ownership_proof_ttl_seconds = seconds;
        self
    }

    /// Set the lifetime of pending tenant invitations in seconds.
    #[must_use]
    pub fn with_tenant_invitation_ttl_seconds(mut self, seconds: u64) -> Self {
        self.tenant_invitation_ttl_seconds = seconds;
        self
    }

    /// Return the configured sender email address or `noreply@<issuer-host>`.
    #[must_use]
    pub fn effective_email_from(&self) -> String {
        if let Some(from) = self.email_from.as_deref().map(str::trim) {
            if !from.is_empty() {
                return from.to_string();
            }
        }
        let host = url::Url::parse(&self.issuer_url)
            .ok()
            .and_then(|u| u.host_str().map(str::to_string))
            .filter(|h| !h.is_empty())
            .unwrap_or_else(|| "localhost".to_string());
        format!("noreply@{host}")
    }

    /// Return the magic link base URL without a trailing slash.
    #[must_use]
    pub fn effective_magic_link_base_url(&self) -> &str {
        self.magic_link_base_url
            .as_deref()
            .filter(|u| !u.trim().is_empty())
            .unwrap_or(&self.issuer_url)
            .trim_end_matches('/')
    }
}

impl core::fmt::Debug for IdpConfig {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("IdpConfig")
            .field("issuer_url", &self.issuer_url)
            .field("access_token_ttl", &self.access_token_ttl)
            .field("refresh_token_ttl", &self.refresh_token_ttl)
            .field("session_ttl", &self.session_ttl)
            .field("require_pkce", &self.require_pkce)
            .field("max_request_body_bytes", &self.max_request_body_bytes)
            .field("dev_mode", &self.dev_mode)
            .field("tos_code_ttl", &self.tos_code_ttl)
            .field("mfa_challenge_ttl", &self.mfa_challenge_ttl)
            .field("totp_keys", &self.totp_keys)
            .field("vault_keys", &self.vault_keys)
            .field("secure_cookies", &self.secure_cookies)
            .field("totp_enrollment_ttl", &self.totp_enrollment_ttl)
            .field("totp_algorithm", &self.totp_algorithm)
            .field("sweep_interval", &self.sweep_interval)
            .field("allow_non_atomic_cache", &self.allow_non_atomic_cache)
            .field("tos_page_url", &self.tos_page_url)
            .field("audit_required", &self.audit_required)
            .field("max_audit_error_chars", &self.max_audit_error_chars)
            .field("bootstrap_admin_emails", &self.bootstrap_admin_emails)
            .field("allowed_origins", &self.allowed_origins)
            .field("strict_csrf_headers", &self.strict_csrf_headers)
            .field("password_reset_ttl", &self.password_reset_ttl)
            .field("social_auth_ttl", &self.social_auth_ttl)
            .field("email_from", &self.email_from)
            .field("magic_link_ttl_seconds", &self.magic_link_ttl_seconds)
            .field("magic_link_base_url", &self.magic_link_base_url)
            .field("email_otp_ttl_seconds", &self.email_otp_ttl_seconds)
            .field("email_otp_max_attempts", &self.email_otp_max_attempts)
            .field("email_otp_length", &self.email_otp_length)
            .field("platform_owner_email", &self.platform_owner_email)
            .field(
                "ownership_proof_ttl_seconds",
                &self.ownership_proof_ttl_seconds,
            )
            .field(
                "tenant_invitation_ttl_seconds",
                &self.tenant_invitation_ttl_seconds,
            )
            .finish_non_exhaustive()
    }
}
