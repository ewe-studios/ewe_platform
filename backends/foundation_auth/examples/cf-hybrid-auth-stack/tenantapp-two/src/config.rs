//! Runtime configuration for TenantApp Two.
//!
//! All size caps and timeouts live on [`AppConfig`] and [`LocalAuthzLimits`]
//! with documented defaults rather than hard-coded path constants.

use url::Url;

use crate::local_vault::{
    LocalVaultLimits, DEFAULT_MAX_CATEGORY_LEN, DEFAULT_MAX_KEY_LEN, DEFAULT_MAX_SECRETS,
    DEFAULT_MAX_SECRET_VALUE_BYTES,
};

/// Default OpenID Connect (OIDC) transaction cookie lifetime in seconds (5 minutes).
/// Matches the authorization code lifetime in Auth Core.
pub const DEFAULT_TX_TTL_SECS: i64 = 300;

/// Default minimum session cookie lifetime in seconds (1 minute).
pub const DEFAULT_MIN_SESSION_MAX_AGE_SECS: i64 = 60;

/// Default maximum request body size in bytes (64 KiB).
/// Matches common small JSON control-plane limits (for example, Caddy and Go handlers).
pub const DEFAULT_MAX_BODY_BYTES: usize = 65_536;

/// Default maximum number of local roles per tenant product instance.
pub const DEFAULT_MAX_ROLES: usize = 64;

/// Default maximum number of local members per tenant product instance.
pub const DEFAULT_MAX_MEMBERS: usize = 1_024;

/// Default maximum number of local resources per tenant product instance.
pub const DEFAULT_MAX_RESOURCES: usize = 1_024;

/// Configuration limits for the local role-based access control (RBAC) store.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalAuthzLimits {
    /// Maximum number of local roles allowed in the store.
    pub max_roles: usize,
    /// Maximum number of local members allowed in the store.
    pub max_members: usize,
    /// Maximum number of local resources allowed in the store.
    pub max_resources: usize,
}

impl Default for LocalAuthzLimits {
    fn default() -> Self {
        Self {
            max_roles: DEFAULT_MAX_ROLES,
            max_members: DEFAULT_MAX_MEMBERS,
            max_resources: DEFAULT_MAX_RESOURCES,
        }
    }
}

/// Complete configuration for TenantApp Two.
#[derive(Debug, Clone)]
pub struct AppConfig {
    /// Base URL of the Auth Core issuer without a trailing slash.
    pub issuer_url: String,
    /// Public origin URL of TenantApp Two without a trailing slash.
    pub app_base_url: String,
    /// OAuth 2.0 public client identifier registered in Auth Core.
    pub client_id: String,
    /// Tenant identifier that every accepted token must match.
    pub tenant_id: String,
    /// Display name shown in HTML pages and API responses.
    pub tenant_name: String,
    /// Secret used to sign short-lived OIDC transaction cookies with HMAC-SHA256.
    pub state_secret: String,
    /// Optional email addresses granted the local `app_admin` role on startup.
    pub local_admin_emails: Vec<String>,
    /// Optional Auth Core subjects granted the local `app_admin` role on startup.
    pub local_admin_subs: Vec<String>,
    /// Optional local role assigned to authenticated tenant members with no explicit record.
    /// Defaults to `None` (deny by default).
    pub local_default_role: Option<String>,
    /// Optional JSON document used to seed local roles, members, and resources.
    pub local_authz_seed_json: Option<String>,
    /// OIDC transaction cookie lifetime in seconds.
    pub tx_ttl_secs: i64,
    /// Minimum session cookie `Max-Age` in seconds.
    pub min_session_max_age_secs: i64,
    /// Maximum JSON request body size accepted by local API endpoints.
    pub max_body_bytes: usize,
    /// Capacity limits for the local RBAC store.
    pub local_authz_limits: LocalAuthzLimits,
    /// Optional dedicated encryption key material for the isolated app vault.
    pub vault_key: Option<String>,
    /// Capacity and size limits for the isolated app vault.
    pub vault_limits: LocalVaultLimits,
}

impl AppConfig {
    /// Load configuration from a key-value lookup function.
    ///
    /// Fails closed when any required variable or secret is missing.
    pub fn load_with<F>(req_url: &Url, get_value: F) -> Result<Self, String>
    where
        F: Fn(&str) -> Option<String>,
    {
        let clean = |name: &str| {
            get_value(name)
                .map(|value| value.trim().to_string())
                .filter(|value| !value.is_empty())
        };

        let issuer_url = clean("AUTH_ISSUER_URL")
            .ok_or_else(|| "AUTH_ISSUER_URL variable is required".to_string())?
            .trim_end_matches('/')
            .to_string();
        Url::parse(&issuer_url)
            .map_err(|err| format!("AUTH_ISSUER_URL is not a valid URL: {err}"))?;

        let app_base_url = clean("APP_BASE_URL")
            .unwrap_or_else(|| req_url.origin().ascii_serialization())
            .trim_end_matches('/')
            .to_string();
        Url::parse(&app_base_url)
            .map_err(|err| format!("APP_BASE_URL is not a valid URL: {err}"))?;

        let client_id = clean("OIDC_CLIENT_ID")
            .ok_or_else(|| "OIDC_CLIENT_ID variable is required".to_string())?;
        let tenant_id =
            clean("TENANT_ID").ok_or_else(|| "TENANT_ID variable is required".to_string())?;
        let tenant_name = clean("TENANT_NAME").unwrap_or_else(|| tenant_id.clone());
        let state_secret = clean("APP_STATE_SECRET")
            .ok_or_else(|| "APP_STATE_SECRET secret is required".to_string())?;

        let local_admin_emails = parse_csv(clean("LOCAL_ADMIN_EMAILS"), true);
        let local_admin_subs = parse_csv(clean("LOCAL_ADMIN_SUBS"), false);
        let local_default_role = clean("LOCAL_DEFAULT_ROLE");
        let local_authz_seed_json = clean("LOCAL_AUTHZ_SEED_JSON");

        let tx_ttl_secs = parse_positive_i64(clean("OIDC_TX_TTL_SECS"), DEFAULT_TX_TTL_SECS)?;
        let max_body_bytes =
            parse_positive_usize(clean("MAX_BODY_BYTES"), DEFAULT_MAX_BODY_BYTES)?;
        let max_roles = parse_positive_usize(clean("LOCAL_MAX_ROLES"), DEFAULT_MAX_ROLES)?;
        let max_members = parse_positive_usize(clean("LOCAL_MAX_MEMBERS"), DEFAULT_MAX_MEMBERS)?;
        let max_resources =
            parse_positive_usize(clean("LOCAL_MAX_RESOURCES"), DEFAULT_MAX_RESOURCES)?;
        let vault_key = clean("APP_VAULT_KEY");
        let vault_max_secrets =
            parse_positive_usize(clean("VAULT_MAX_SECRETS"), DEFAULT_MAX_SECRETS)?;
        let vault_max_secret_value_bytes = parse_positive_usize(
            clean("VAULT_MAX_SECRET_VALUE_BYTES"),
            DEFAULT_MAX_SECRET_VALUE_BYTES,
        )?;
        let vault_max_key_len =
            parse_positive_usize(clean("VAULT_MAX_KEY_LEN"), DEFAULT_MAX_KEY_LEN)?;
        let vault_max_category_len =
            parse_positive_usize(clean("VAULT_MAX_CATEGORY_LEN"), DEFAULT_MAX_CATEGORY_LEN)?;

        Ok(Self {
            issuer_url,
            app_base_url,
            client_id,
            tenant_id,
            tenant_name,
            state_secret,
            local_admin_emails,
            local_admin_subs,
            local_default_role,
            local_authz_seed_json,
            tx_ttl_secs,
            min_session_max_age_secs: DEFAULT_MIN_SESSION_MAX_AGE_SECS,
            max_body_bytes,
            local_authz_limits: LocalAuthzLimits {
                max_roles,
                max_members,
                max_resources,
            },
            vault_key,
            vault_limits: LocalVaultLimits {
                max_secrets: vault_max_secrets,
                max_secret_value_bytes: vault_max_secret_value_bytes,
                max_key_len: vault_max_key_len,
                max_category_len: vault_max_category_len,
            },
        })
    }

    /// Return the `; Secure` cookie attribute when the app runs over HTTPS.
    #[must_use]
    pub fn secure_cookie_attr(&self) -> &'static str {
        if self.app_base_url.starts_with("https://") {
            "; Secure"
        } else {
            ""
        }
    }

    /// Return the callback URL registered for standard OIDC redirects.
    #[must_use]
    pub fn callback_url(&self) -> String {
        format!("{}/callback", self.app_base_url)
    }

    /// Return the popup relay callback URL registered in Auth Core.
    #[must_use]
    pub fn popup_callback_url(&self) -> String {
        format!("{}/popup-callback", self.app_base_url)
    }

    /// Return the normalized origin string of `AUTH_ISSUER_URL`.
    #[must_use]
    pub fn issuer_origin(&self) -> String {
        Url::parse(&self.issuer_url)
            .map(|u| u.origin().ascii_serialization())
            .unwrap_or_else(|_| self.issuer_url.clone())
    }

    /// Return the normalized origin string of `APP_BASE_URL`.
    #[must_use]
    pub fn app_origin(&self) -> String {
        Url::parse(&self.app_base_url)
            .map(|u| u.origin().ascii_serialization())
            .unwrap_or_else(|_| self.app_base_url.clone())
    }

    /// Return a stable fingerprint of the initial local authorization settings.
    #[must_use]
    pub fn seed_fingerprint(&self) -> String {
        format!(
            "{}|{}|{}|{}|{}",
            self.tenant_id,
            self.local_admin_emails.join(","),
            self.local_admin_subs.join(","),
            self.local_default_role.as_deref().unwrap_or(""),
            self.local_authz_seed_json.as_deref().unwrap_or(""),
        )
    }

    /// Build a Content Security Policy (CSP) header tailored for embedded sign-in strategies.
    #[must_use]
    pub fn html_csp(&self) -> String {
        let issuer_origin = self.issuer_origin();
        format!(
            "default-src 'self'; style-src 'unsafe-inline'; script-src 'unsafe-inline'; connect-src 'self' {issuer_origin}; frame-src {issuer_origin}; frame-ancestors 'none'; base-uri 'self'; form-action 'self' {issuer_origin}"
        )
    }
}

/// Sanitize an optional post-login redirect path to block open redirects.
#[must_use]
pub fn sanitize_return_to(raw: Option<&str>) -> String {
    let Some(value) = raw.map(str::trim).filter(|s| !s.is_empty()) else {
        return "/".to_string();
    };
    if !value.starts_with('/') || value.starts_with("//") || value.contains('\\') {
        return "/".to_string();
    }
    if value.chars().any(char::is_control) {
        return "/".to_string();
    }
    value.to_string()
}

fn parse_csv(raw: Option<String>, lowercase: bool) -> Vec<String> {
    let Some(value) = raw else {
        return Vec::new();
    };
    value
        .split(',')
        .map(str::trim)
        .filter(|entry| !entry.is_empty())
        .map(|entry| {
            if lowercase {
                entry.to_ascii_lowercase()
            } else {
                entry.to_string()
            }
        })
        .collect()
}

fn parse_positive_i64(raw: Option<String>, default: i64) -> Result<i64, String> {
    match raw {
        None => Ok(default),
        Some(value) => value
            .parse::<i64>()
            .ok()
            .filter(|n| *n > 0)
            .ok_or_else(|| format!("expected positive integer, got '{value}'")),
    }
}

fn parse_positive_usize(raw: Option<String>, default: usize) -> Result<usize, String> {
    match raw {
        None => Ok(default),
        Some(value) => value
            .parse::<usize>()
            .ok()
            .filter(|n| *n > 0)
            .ok_or_else(|| format!("expected positive integer, got '{value}'")),
    }
}
