//! Explicit authentication modes for provider executions.
//!
//! Callers pass credentials explicitly in each request. The runtime never reads
//! local command line interface (CLI) credential stores, operating system (OS)
//! keychains, or ambient environment variables.

use std::collections::BTreeSet;
use std::fmt;

use serde::{Deserialize, Serialize};
use zeroize::Zeroize;

use crate::error::StructuredError;

/// Allowed authentication mode category without secret material.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuthModeKind {
    /// Static Application Programming Interface (API) key authentication.
    ApiKey,
    /// Explicit bearer token authentication.
    BearerToken,
    /// Explicit cloud provider credentials with named secret fields.
    CloudCredentials,
}

impl fmt::Display for AuthModeKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ApiKey => f.write_str("api_key"),
            Self::BearerToken => f.write_str("bearer_token"),
            Self::CloudCredentials => f.write_str("cloud_credentials"),
        }
    }
}

/// Explicit cloud credentials with named secret fields.
///
/// At least one of `secret_access_key`, `session_token`, or `private_key` must
/// be present and non-empty. All secret fields redact in `Debug` output and
/// zeroize on drop.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CloudCredentials {
    /// Cloud access identifier.
    pub access_key_id: String,
    /// Optional cloud secret access key.
    pub secret_access_key: Option<String>,
    /// Optional temporary cloud session token.
    pub session_token: Option<String>,
    /// Optional private signing key.
    pub private_key: Option<String>,
    /// Target cloud region identifier.
    pub region: String,
}

impl CloudCredentials {
    /// Creates cloud credentials with an access identifier, secret key, and region.
    #[must_use]
    pub fn with_secret_key(
        access_key_id: impl Into<String>,
        secret_access_key: impl Into<String>,
        region: impl Into<String>,
    ) -> Self {
        Self {
            access_key_id: access_key_id.into(),
            secret_access_key: Some(secret_access_key.into()),
            session_token: None,
            private_key: None,
            region: region.into(),
        }
    }

    /// Sets the optional temporary session token.
    #[must_use]
    pub fn with_session_token(mut self, session_token: impl Into<String>) -> Self {
        self.session_token = Some(session_token.into());
        self
    }

    /// Sets the optional private signing key.
    #[must_use]
    pub fn with_private_key(mut self, private_key: impl Into<String>) -> Self {
        self.private_key = Some(private_key.into());
        self
    }

    /// Validates that required fields and at least one secret field are non-empty.
    ///
    /// # Errors
    ///
    /// Returns an `Authentication` error when any required field is empty, any
    /// supplied secret field is empty, or no secret field is provided.
    pub fn validate(&self) -> Result<(), StructuredError> {
        if self.access_key_id.trim().is_empty() {
            return Err(StructuredError::authentication(
                "cloud access_key_id must not be empty",
            ));
        }
        if self.region.trim().is_empty() {
            return Err(StructuredError::authentication(
                "cloud region must not be empty",
            ));
        }
        if let Some(secret) = &self.secret_access_key {
            if secret.trim().is_empty() {
                return Err(StructuredError::authentication(
                    "cloud secret_access_key must not be empty when provided",
                ));
            }
        }
        if let Some(token) = &self.session_token {
            if token.trim().is_empty() {
                return Err(StructuredError::authentication(
                    "cloud session_token must not be empty when provided",
                ));
            }
        }
        if let Some(key) = &self.private_key {
            if key.trim().is_empty() {
                return Err(StructuredError::authentication(
                    "cloud private_key must not be empty when provided",
                ));
            }
        }
        let has_secret = self.secret_access_key.is_some()
            || self.session_token.is_some()
            || self.private_key.is_some();
        if !has_secret {
            return Err(StructuredError::authentication(
                "cloud credentials require at least one secret field",
            ));
        }
        Ok(())
    }

    /// Collects all non-empty credential values for secret redaction.
    #[must_use]
    pub fn collect_secrets(&self) -> Vec<String> {
        let mut secrets = Vec::new();
        if !self.access_key_id.trim().is_empty() {
            secrets.push(self.access_key_id.clone());
        }
        if let Some(secret) = &self.secret_access_key {
            if !secret.trim().is_empty() {
                secrets.push(secret.clone());
            }
        }
        if let Some(token) = &self.session_token {
            if !token.trim().is_empty() {
                secrets.push(token.clone());
            }
        }
        if let Some(key) = &self.private_key {
            if !key.trim().is_empty() {
                secrets.push(key.clone());
            }
        }
        secrets
    }
}

impl fmt::Debug for CloudCredentials {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CloudCredentials")
            .field("access_key_id", &"<redacted>")
            .field(
                "secret_access_key",
                &self.secret_access_key.as_ref().map(|_| "<redacted>"),
            )
            .field(
                "session_token",
                &self.session_token.as_ref().map(|_| "<redacted>"),
            )
            .field(
                "private_key",
                &self.private_key.as_ref().map(|_| "<redacted>"),
            )
            .field("region", &self.region)
            .finish()
    }
}

impl Drop for CloudCredentials {
    fn drop(&mut self) {
        self.access_key_id.zeroize();
        if let Some(secret) = &mut self.secret_access_key {
            secret.zeroize();
        }
        if let Some(token) = &mut self.session_token {
            token.zeroize();
        }
        if let Some(key) = &mut self.private_key {
            key.zeroize();
        }
    }
}

/// Explicit caller authentication mode for one provider execution.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "mode", rename_all = "snake_case")]
pub enum AuthMode {
    /// Explicit API key.
    ApiKey {
        /// Secret API key string.
        key: String,
    },
    /// Explicit bearer token.
    BearerToken {
        /// Secret bearer token string.
        token: String,
    },
    /// Explicit cloud credentials.
    CloudCredentials(CloudCredentials),
}

impl AuthMode {
    /// Creates an explicit API key authentication mode.
    #[must_use]
    pub fn api_key(key: impl Into<String>) -> Self {
        Self::ApiKey { key: key.into() }
    }

    /// Creates an explicit bearer token authentication mode.
    #[must_use]
    pub fn bearer_token(token: impl Into<String>) -> Self {
        Self::BearerToken {
            token: token.into(),
        }
    }

    /// Creates an explicit cloud credentials authentication mode.
    #[must_use]
    pub fn cloud_credentials(credentials: CloudCredentials) -> Self {
        Self::CloudCredentials(credentials)
    }

    /// Returns the authentication category tag for this credential.
    #[must_use]
    pub const fn kind(&self) -> AuthModeKind {
        match self {
            Self::ApiKey { .. } => AuthModeKind::ApiKey,
            Self::BearerToken { .. } => AuthModeKind::BearerToken,
            Self::CloudCredentials(_) => AuthModeKind::CloudCredentials,
        }
    }

    /// Validates that every required secret field is present and non-empty.
    ///
    /// # Errors
    ///
    /// Returns an `Authentication` error when the credential is empty or malformed.
    pub fn validate(&self) -> Result<(), StructuredError> {
        match self {
            Self::ApiKey { key } => {
                if key.trim().is_empty() {
                    return Err(StructuredError::authentication("API key must not be empty"));
                }
                Ok(())
            }
            Self::BearerToken { token } => {
                if token.trim().is_empty() {
                    return Err(StructuredError::authentication(
                        "bearer token must not be empty",
                    ));
                }
                Ok(())
            }
            Self::CloudCredentials(creds) => creds.validate(),
        }
    }

    /// Validates the credential and checks that the provider permits its mode.
    ///
    /// # Errors
    ///
    /// Returns an `Authentication` error when validation fails or the mode is disallowed.
    pub fn validate_for_provider(
        &self,
        allowed_modes: &BTreeSet<AuthModeKind>,
    ) -> Result<(), StructuredError> {
        self.validate()?;
        let kind = self.kind();
        if !allowed_modes.contains(&kind) {
            return Err(StructuredError::authentication(format!(
                "authentication mode '{kind}' is not allowed for this provider"
            )));
        }
        Ok(())
    }

    /// Collects all secret strings carried by this authentication mode.
    #[must_use]
    pub fn collect_secrets(&self) -> Vec<String> {
        match self {
            Self::ApiKey { key } => {
                if key.trim().is_empty() {
                    Vec::new()
                } else {
                    vec![key.clone()]
                }
            }
            Self::BearerToken { token } => {
                if token.trim().is_empty() {
                    Vec::new()
                } else {
                    vec![token.clone()]
                }
            }
            Self::CloudCredentials(creds) => creds.collect_secrets(),
        }
    }
}

impl fmt::Debug for AuthMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ApiKey { .. } => f
                .debug_struct("ApiKey")
                .field("key", &"<redacted>")
                .finish(),
            Self::BearerToken { .. } => f
                .debug_struct("BearerToken")
                .field("token", &"<redacted>")
                .finish(),
            Self::CloudCredentials(creds) => {
                f.debug_tuple("CloudCredentials").field(creds).finish()
            }
        }
    }
}

impl Drop for AuthMode {
    fn drop(&mut self) {
        match self {
            Self::ApiKey { key } => key.zeroize(),
            Self::BearerToken { token } => token.zeroize(),
            Self::CloudCredentials(_) => {}
        }
    }
}
