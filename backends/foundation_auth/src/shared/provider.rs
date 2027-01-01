//! Upstream identity provider entity for social login.
//!
//! WHY: the `IdP` brokers authentication through upstream providers (Google,
//! GitHub, Facebook, ...). Each configured provider is stored as an
//! `UpstreamProvider` row; its client secret is encrypted at rest.
//!
//! WHAT: `UpstreamProvider` (config), `ProviderType` (OIDC vs `OAuth2`), and
//! `ProviderMapping` (claim → user-field mapping rules).
//!
//! HOW: plain serde structs. Persistence + encryption live in
//! `services::provider_service`. `scopes` and `mapping_config` are stored as
//! JSON strings in SQL and parsed on read.

use serde::{Deserialize, Serialize};

/// How the `IdP` talks to an upstream provider.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ProviderType {
    /// Full OIDC: discovery document + userinfo endpoint + ID token.
    Oidc,
    /// `OAuth2` only: explicit authorize/token/userinfo URLs, no ID token.
    Oauth2,
}

impl ProviderType {
    /// Wire representation stored in the `provider_type` column.
    #[must_use]
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Oidc => "oidc",
            Self::Oauth2 => "oauth2",
        }
    }

    /// Parse from the stored column value. Unknown values default to `Oidc`.
    #[must_use]
    pub fn from_str_lenient(s: &str) -> Self {
        match s {
            "oauth2" => Self::Oauth2,
            _ => Self::Oidc,
        }
    }
}

impl core::fmt::Display for ProviderType {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Maps upstream profile claim names to our normalized `User` fields.
///
/// Defaults follow OIDC standard claim names. OAuth2-only providers (e.g.
/// GitHub uses `id`/`login`) override the relevant fields.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderMapping {
    /// Claim holding the email address. Default: `"email"`.
    pub email_field: String,
    /// Claim holding email-verified status. Default: `"email_verified"`.
    pub email_verified_field: String,
    /// Claim holding the display name. Default: `"name"`.
    pub name_field: String,
    /// Claim holding the stable subject id. Default: `"sub"` (OIDC) / `"id"` (`OAuth2`).
    pub subject_field: String,
    /// Claim holding the preferred username. Default: `"preferred_username"`.
    pub username_field: Option<String>,
}

impl Default for ProviderMapping {
    fn default() -> Self {
        Self {
            email_field: "email".into(),
            email_verified_field: "email_verified".into(),
            name_field: "name".into(),
            subject_field: "sub".into(),
            username_field: Some("preferred_username".into()),
        }
    }
}

impl ProviderMapping {
    /// Claim mapping for Facebook Graph API `/me?fields=id,name,email`.
    #[must_use]
    pub fn facebook() -> Self {
        Self {
            email_field: "email".into(),
            email_verified_field: "email_verified".into(),
            name_field: "name".into(),
            subject_field: "id".into(),
            username_field: None,
        }
    }

    /// Claim mapping for X API v2 `/2/users/me` responses wrapped in `data`.
    #[must_use]
    pub fn x() -> Self {
        Self {
            email_field: "data.email".into(),
            email_verified_field: "data.email_verified".into(),
            name_field: "data.name".into(),
            subject_field: "data.id".into(),
            username_field: Some("data.username".into()),
        }
    }
}

/// Default Google `OpenID` Connect (OIDC) issuer URL.
pub const GOOGLE_DEFAULT_ISSUER: &str = "https://accounts.google.com";
/// Default Facebook OAuth 2.0 dialog endpoint.
pub const FACEBOOK_DEFAULT_AUTH_URL: &str = "https://www.facebook.com/v21.0/dialog/oauth";
/// Default Facebook Graph API base URL.
pub const FACEBOOK_DEFAULT_GRAPH_BASE: &str = "https://graph.facebook.com/v21.0";
/// Default X OAuth 2.0 authorization endpoint.
pub const X_DEFAULT_AUTH_URL: &str = "https://x.com/i/oauth2/authorize";
/// Default X API base URL.
pub const X_DEFAULT_API_BASE: &str = "https://api.x.com";

/// A configured upstream identity provider.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpstreamProvider {
    /// Slug id: `"google"`, `"github"`, or a custom label.
    pub id: String,
    /// Human-readable display name.
    pub name: String,
    /// OIDC or `OAuth2`.
    pub provider_type: ProviderType,
    /// Upstream-issued client id (public).
    pub client_id: String,
    /// Encrypted client secret: `nonce || ciphertext`. `None` until set.
    pub client_secret_ciphertext: Option<Vec<u8>>,
    /// Identifies the key used to encrypt `client_secret_ciphertext` (for rotation).
    pub encryption_key_id: String,
    /// Authorization endpoint (required when there's no `discovery_url`).
    pub authorization_url: Option<String>,
    /// Token endpoint (required when there's no `discovery_url`).
    pub token_url: Option<String>,
    /// Userinfo endpoint (`OAuth2` providers without OIDC discovery).
    pub userinfo_url: Option<String>,
    /// OIDC discovery `.well-known` URL. When set, endpoints are discovered.
    pub discovery_url: Option<String>,
    /// Requested scopes, e.g. `["openid", "email", "profile"]`.
    pub scopes: Vec<String>,
    /// Whether this provider is offered for login.
    pub is_active: bool,
    /// Claim → user-field mapping rules.
    pub mapping_config: ProviderMapping,
    /// Creation time (epoch millis).
    pub created_at: i64,
    /// Last update time (epoch millis).
    pub updated_at: i64,
}

impl UpstreamProvider {
    /// Whether the provider has enough config to build an authorize URL:
    /// either an OIDC discovery URL, or explicit authorization + token URLs.
    #[must_use]
    pub fn has_endpoints(&self) -> bool {
        self.discovery_url.is_some()
            || (self.authorization_url.is_some() && self.token_url.is_some())
    }

    /// Build a Google OIDC provider preset using Google's production issuer.
    #[must_use]
    pub fn google(client_id: impl Into<String>) -> Self {
        Self::google_with_issuer(client_id, GOOGLE_DEFAULT_ISSUER)
    }

    /// Build a Google OIDC provider preset using a custom issuer base URL.
    #[must_use]
    pub fn google_with_issuer(client_id: impl Into<String>, issuer_base: impl AsRef<str>) -> Self {
        let base = issuer_base.as_ref().trim_end_matches('/');
        Self {
            id: "google".into(),
            name: "Google".into(),
            provider_type: ProviderType::Oidc,
            client_id: client_id.into(),
            client_secret_ciphertext: None,
            encryption_key_id: "default".into(),
            authorization_url: None,
            token_url: None,
            userinfo_url: None,
            discovery_url: Some(format!("{base}/.well-known/openid-configuration")),
            scopes: vec!["openid".into(), "email".into(), "profile".into()],
            is_active: true,
            mapping_config: ProviderMapping::default(),
            created_at: 0,
            updated_at: 0,
        }
    }

    /// Build a Facebook OAuth 2.0 provider preset using Facebook's production endpoints.
    #[must_use]
    pub fn facebook(client_id: impl Into<String>) -> Self {
        let graph = FACEBOOK_DEFAULT_GRAPH_BASE.trim_end_matches('/');
        Self {
            id: "facebook".into(),
            name: "Facebook".into(),
            provider_type: ProviderType::Oauth2,
            client_id: client_id.into(),
            client_secret_ciphertext: None,
            encryption_key_id: "default".into(),
            authorization_url: Some(FACEBOOK_DEFAULT_AUTH_URL.into()),
            token_url: Some(format!("{graph}/oauth/access_token")),
            userinfo_url: Some(format!("{graph}/me?fields=id,name,email")),
            discovery_url: None,
            scopes: vec!["email".into(), "public_profile".into()],
            is_active: true,
            mapping_config: ProviderMapping::facebook(),
            created_at: 0,
            updated_at: 0,
        }
    }

    /// Build a Facebook OAuth 2.0 provider preset using a custom API base URL.
    #[must_use]
    pub fn facebook_with_base_url(client_id: impl Into<String>, api_base: impl AsRef<str>) -> Self {
        let base = api_base.as_ref().trim_end_matches('/');
        Self {
            id: "facebook".into(),
            name: "Facebook".into(),
            provider_type: ProviderType::Oauth2,
            client_id: client_id.into(),
            client_secret_ciphertext: None,
            encryption_key_id: "default".into(),
            authorization_url: Some(format!("{base}/dialog/oauth")),
            token_url: Some(format!("{base}/oauth/access_token")),
            userinfo_url: Some(format!("{base}/me?fields=id,name,email")),
            discovery_url: None,
            scopes: vec!["email".into(), "public_profile".into()],
            is_active: true,
            mapping_config: ProviderMapping::facebook(),
            created_at: 0,
            updated_at: 0,
        }
    }

    /// Build an X OAuth 2.0 provider preset with mandatory PKCE S256.
    #[must_use]
    pub fn x(client_id: impl Into<String>) -> Self {
        let api = X_DEFAULT_API_BASE.trim_end_matches('/');
        Self {
            id: "x".into(),
            name: "X".into(),
            provider_type: ProviderType::Oauth2,
            client_id: client_id.into(),
            client_secret_ciphertext: None,
            encryption_key_id: "default".into(),
            authorization_url: Some(X_DEFAULT_AUTH_URL.into()),
            token_url: Some(format!("{api}/2/oauth2/token")),
            userinfo_url: Some(format!(
                "{api}/2/users/me?user.fields=id,name,username,confirmed_email"
            )),
            discovery_url: None,
            scopes: vec!["users.read".into(), "tweet.read".into()],
            is_active: true,
            mapping_config: ProviderMapping::x(),
            created_at: 0,
            updated_at: 0,
        }
    }

    /// Build an X OAuth 2.0 provider preset using a custom API base URL.
    #[must_use]
    pub fn x_with_base_url(client_id: impl Into<String>, api_base: impl AsRef<str>) -> Self {
        let base = api_base.as_ref().trim_end_matches('/');
        Self {
            id: "x".into(),
            name: "X".into(),
            provider_type: ProviderType::Oauth2,
            client_id: client_id.into(),
            client_secret_ciphertext: None,
            encryption_key_id: "default".into(),
            authorization_url: Some(format!("{base}/i/oauth2/authorize")),
            token_url: Some(format!("{base}/2/oauth2/token")),
            userinfo_url: Some(format!(
                "{base}/2/users/me?user.fields=id,name,username,confirmed_email"
            )),
            discovery_url: None,
            scopes: vec!["users.read".into(), "tweet.read".into()],
            is_active: true,
            mapping_config: ProviderMapping::x(),
            created_at: 0,
            updated_at: 0,
        }
    }

    /// Build a legacy `twitter` alias preset backed by X OAuth 2.0 endpoints.
    #[must_use]
    pub fn twitter(client_id: impl Into<String>) -> Self {
        let mut provider = Self::x(client_id);
        provider.id = "twitter".into();
        provider.name = "X".into();
        provider
    }

    /// Build a legacy `twitter` alias preset using a custom API base URL.
    #[must_use]
    pub fn twitter_with_base_url(client_id: impl Into<String>, api_base: impl AsRef<str>) -> Self {
        let mut provider = Self::x_with_base_url(client_id, api_base);
        provider.id = "twitter".into();
        provider.name = "X".into();
        provider
    }
}

/// Fields that can be updated on an existing provider. `None` leaves the
/// current value unchanged. The client secret is updated separately via
/// `ProviderService::set_secret` (it needs encryption).
#[derive(Debug, Clone, Default)]
pub struct ProviderUpdate {
    pub name: Option<String>,
    pub provider_type: Option<ProviderType>,
    pub client_id: Option<String>,
    pub authorization_url: Option<Option<String>>,
    pub token_url: Option<Option<String>>,
    pub userinfo_url: Option<Option<String>>,
    pub discovery_url: Option<Option<String>>,
    pub scopes: Option<Vec<String>>,
    pub is_active: Option<bool>,
    pub mapping_config: Option<ProviderMapping>,
}
