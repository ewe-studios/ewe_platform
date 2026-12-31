//! OAuth 2.0 flows module with PKCE support.

use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use foundation_context::env::{EntropySource, EnvError};
use foundation_core::url::Query;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// OAuth 2.0 configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OAuthConfig {
    /// Client ID.
    pub client_id: String,
    /// Client secret (optional for public clients).
    pub client_secret: Option<String>,
    /// Authorization endpoint URL.
    pub authorization_url: String,
    /// Token endpoint URL.
    pub token_url: String,
    /// Redirect URI.
    pub redirect_uri: String,
    /// Requested scopes (space-separated).
    pub scopes: Vec<String>,
    /// Enable PKCE (recommended for public clients).
    pub pkce_enabled: bool,
    /// Response type (default: "code").
    pub response_type: String,
    /// Grant type.
    pub grant_type: String,
    // Feature 07: OIDC nonce for anti-replay protection.
    /// OIDC nonce parameter (binds ID token to specific auth request).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nonce: Option<String>,
    /// Most of a non-2xx response body read for its error message; the rest is
    /// never read. Default 64 KiB.
    #[serde(default = "default_max_error_body")]
    pub max_error_body: usize,
}

/// Default cap on an error body read for its message (64 KiB).
fn default_max_error_body() -> usize {
    crate::shared::body::DEFAULT_MAX_ERROR_BODY
}

impl Default for OAuthConfig {
    fn default() -> Self {
        Self {
            client_id: String::new(),
            client_secret: None,
            authorization_url: String::new(),
            token_url: String::new(),
            redirect_uri: String::new(),
            scopes: Vec::new(),
            pkce_enabled: true,
            response_type: "code".to_string(),
            grant_type: "authorization_code".to_string(),
            nonce: None,
            max_error_body: crate::shared::body::DEFAULT_MAX_ERROR_BODY,
        }
    }
}

impl OAuthConfig {
    /// Create a new OAuth config builder.
    #[must_use]
    pub fn builder() -> OAuthConfigBuilder {
        OAuthConfigBuilder::new()
    }

    /// Validate the configuration.
    ///
    /// # Errors
    ///
    /// Returns an `OAuthError` if any required field is missing.
    pub fn validate(&self) -> Result<(), OAuthError> {
        if self.client_id.is_empty() {
            return Err(OAuthError::MissingClientId);
        }
        if self.authorization_url.is_empty() {
            return Err(OAuthError::MissingAuthorizationUrl);
        }
        if self.token_url.is_empty() {
            return Err(OAuthError::MissingTokenUrl);
        }
        if self.redirect_uri.is_empty() {
            return Err(OAuthError::MissingRedirectUri);
        }
        Ok(())
    }
}

/// Builder for [`OAuthConfig`].
pub struct OAuthConfigBuilder {
    config: OAuthConfig,
}

impl OAuthConfigBuilder {
    #[must_use]
    pub fn new() -> Self {
        Self {
            config: OAuthConfig::default(),
        }
    }

    #[must_use]
    pub fn client_id(mut self, client_id: impl Into<String>) -> Self {
        self.config.client_id = client_id.into();
        self
    }

    #[must_use]
    pub fn client_secret(mut self, client_secret: impl Into<String>) -> Self {
        self.config.client_secret = Some(client_secret.into());
        self
    }

    #[must_use]
    pub fn authorization_url(mut self, url: impl Into<String>) -> Self {
        self.config.authorization_url = url.into();
        self
    }

    #[must_use]
    pub fn token_url(mut self, url: impl Into<String>) -> Self {
        self.config.token_url = url.into();
        self
    }

    #[must_use]
    pub fn redirect_uri(mut self, uri: impl Into<String>) -> Self {
        self.config.redirect_uri = uri.into();
        self
    }

    #[must_use]
    pub fn scopes(mut self, scopes: Vec<String>) -> Self {
        self.config.scopes = scopes;
        self
    }

    #[must_use]
    pub fn scope(mut self, scope: impl Into<String>) -> Self {
        self.config.scopes.push(scope.into());
        self
    }

    #[must_use]
    pub fn pkce_enabled(mut self, enabled: bool) -> Self {
        self.config.pkce_enabled = enabled;
        self
    }

    #[must_use]
    pub fn response_type(mut self, response_type: impl Into<String>) -> Self {
        self.config.response_type = response_type.into();
        self
    }

    // Feature 07: OIDC nonce support.
    #[must_use]
    pub fn nonce(mut self, nonce: String) -> Self {
        self.config.nonce = Some(nonce);
        self
    }

    /// Cap an error body read for its message at `bytes`.
    #[must_use]
    pub fn max_error_body(mut self, bytes: usize) -> Self {
        self.config.max_error_body = bytes;
        self
    }

    #[must_use]
    pub fn build(self) -> OAuthConfig {
        self.config
    }
}

impl Default for OAuthConfigBuilder {
    fn default() -> Self {
        Self::new()
    }
}

/// PKCE challenge pair.
#[derive(Debug, Clone)]
pub struct PkceChallenge {
    /// The code verifier (random string).
    pub code_verifier: String,
    /// The code challenge (SHA256 hash of verifier, base64 encoded).
    pub code_challenge: String,
    /// Challenge method (always "S256").
    pub challenge_method: String,
}

impl PkceChallenge {
    /// Generate a new PKCE challenge pair from `entropy`.
    ///
    /// # Errors
    ///
    /// Returns the error of the entropy source.
    pub fn generate(entropy: &dyn EntropySource) -> Result<Self, EnvError> {
        // Generate a random code verifier (43-128 characters)
        let mut bytes = [0u8; 32];
        entropy
            .fill(&mut bytes)
            .map_err(|error| EnvError::source(&error))?;
        let code_verifier = URL_SAFE_NO_PAD.encode(bytes);

        // Generate code challenge (SHA256 hash of verifier)
        let mut hasher = Sha256::new();
        hasher.update(code_verifier.as_bytes());
        let hash = hasher.finalize();
        let code_challenge = URL_SAFE_NO_PAD.encode(hash);

        Ok(Self {
            code_verifier,
            code_challenge,
            challenge_method: "S256".to_string(),
        })
    }
}

/// OAuth manager for handling OAuth flows (shared configuration and URL generation).
///
/// This struct contains only platform-agnostic OAuth configuration and authorization
/// URL generation. Use [`NativeOAuth`] or [`WasmOAuth`] for token exchange methods.
#[derive(Clone)]
pub struct OAuthManager {
    pub(crate) config: OAuthConfig,
}

impl OAuthManager {
    /// Create a new OAuth manager with the given configuration.
    #[must_use]
    pub fn new(config: OAuthConfig) -> Self {
        Self { config }
    }

    /// Get the OAuth configuration.
    #[must_use]
    pub fn config(&self) -> &OAuthConfig {
        &self.config
    }

    /// Generate a random state parameter for CSRF protection from `entropy`.
    ///
    /// # Errors
    ///
    /// Returns the error of the entropy source.
    pub fn generate_state(entropy: &dyn EntropySource) -> Result<String, EnvError> {
        let mut bytes = [0u8; 32];
        entropy
            .fill(&mut bytes)
            .map_err(|error| EnvError::source(&error))?;
        Ok(URL_SAFE_NO_PAD.encode(bytes))
    }

    // Feature 07: Generate a random nonce for OIDC anti-replay protection.
    /// Generates 32 random bytes from `entropy`, base64url encoded.
    ///
    /// # Errors
    ///
    /// Returns the error of the entropy source.
    pub fn generate_nonce(entropy: &dyn EntropySource) -> Result<String, EnvError> {
        let mut bytes = [0u8; 32];
        entropy
            .fill(&mut bytes)
            .map_err(|error| EnvError::source(&error))?;
        Ok(URL_SAFE_NO_PAD.encode(bytes))
    }

    /// Generate the authorization URL with PKCE and nonce support.
    ///
    /// # Errors
    ///
    /// Returns an `OAuthError` if the configuration is invalid, the entropy
    /// source fails, or the URL cannot be parsed.
    pub fn get_authorization_url(
        &self,
        state: &str,
        entropy: &dyn EntropySource,
    ) -> Result<(String, Option<PkceChallenge>), OAuthError> {
        self.config.validate()?;

        let mut query = Query::new();
        query.append("response_type", &self.config.response_type);
        query.append("client_id", &self.config.client_id);
        query.append("redirect_uri", &self.config.redirect_uri);
        query.append("state", state);

        if !self.config.scopes.is_empty() {
            let scopes_joined = self.config.scopes.join(" ");
            query.append("scope", &scopes_joined);
        }

        let pkce = if self.config.pkce_enabled {
            let challenge = PkceChallenge::generate(entropy).map_err(|_| OAuthError::PkceFailed)?;
            query.append("code_challenge", &challenge.code_challenge);
            query.append("code_challenge_method", &challenge.challenge_method);
            Some(challenge)
        } else {
            None
        };

        // Feature 07: Include nonce in authorization URL when set (OIDC only).
        if let Some(ref nonce) = self.config.nonce {
            query.append("nonce", nonce);
        }

        let query_string = query.to_string();
        let base = &self.config.authorization_url;
        let url = if query_string.is_empty() {
            base.clone()
        } else if base.contains('?') {
            format!("{base}&{query_string}")
        } else {
            format!("{base}?{query_string}")
        };

        Ok((url, pkce))
    }

    /// Validate the state parameter.
    #[must_use]
    pub fn validate_state(expected: &str, actual: &str) -> bool {
        expected.as_bytes() == actual.as_bytes()
    }
}

/// OAuth-related errors.
#[derive(derive_more::From, Debug)]
pub enum OAuthError {
    /// Missing client ID.
    MissingClientId,
    /// Missing client secret.
    MissingClientSecret,
    /// Missing authorization URL.
    MissingAuthorizationUrl,
    /// Missing token URL.
    MissingTokenUrl,
    /// Missing redirect URI.
    MissingRedirectUri,
    /// Invalid URL.
    #[from(ignore)]
    InvalidUrl(String),
    /// Invalid state parameter.
    InvalidState,
    /// Token request failed.
    #[from(ignore)]
    TokenRequestFailed(String),
    /// Token endpoint error.
    TokenEndpointError { status: u16, message: String },
    /// Token parse error.
    #[from(ignore)]
    TokenParseError(String),
    /// PKCE generation failed.
    PkceFailed,
}

/// Token response from OAuth server.
#[derive(Debug, Deserialize)]
pub struct TokenResponse {
    pub access_token: String,
    #[serde(default = "default_token_type")]
    pub token_type: String,
    pub expires_in: Option<u64>,
    pub refresh_token: Option<String>,
    pub scope: Option<String>,
    pub id_token: Option<String>,
}

fn default_token_type() -> String {
    "bearer".to_string()
}

impl core::fmt::Display for OAuthError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            OAuthError::MissingClientId => write!(f, "Missing client ID"),
            OAuthError::MissingClientSecret => write!(f, "Missing client secret"),
            OAuthError::MissingAuthorizationUrl => write!(f, "Missing authorization URL"),
            OAuthError::MissingTokenUrl => write!(f, "Missing token URL"),
            OAuthError::MissingRedirectUri => write!(f, "Missing redirect URI"),
            OAuthError::InvalidUrl(s) => write!(f, "Invalid URL: {s}"),
            OAuthError::InvalidState => write!(f, "Invalid state parameter"),
            OAuthError::TokenRequestFailed(s) => write!(f, "Token request failed: {s}"),
            OAuthError::TokenEndpointError { status, message } => {
                write!(f, "Token endpoint error ({status}): {message}")
            }
            OAuthError::TokenParseError(s) => write!(f, "Failed to parse token response: {s}"),
            OAuthError::PkceFailed => write!(f, "PKCE generation failed"),
        }
    }
}

impl std::error::Error for OAuthError {}
