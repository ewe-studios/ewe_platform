//! Verify Cloudflare Access application assertions.

use std::time::Duration;

use foundation_compact::Instant;
use foundation_context::Ctx;
use foundation_netio::DynNetClient;
use jwt_simple::prelude::Token;

use crate::client_auth::{AuthError, AuthMethod, Principal};
use crate::{JwksError, JwksManager};

/// Identity established by one signed Cloudflare Access application assertion.
pub struct VerifiedAccessUser {
    /// The subject and issuer authenticated by the assertion.
    pub principal: Principal,
    /// The email address authenticated by the same assertion.
    pub email: String,
}

/// Limits and trusted settings for one Access application.
pub struct AccessAssertionConfig {
    /// Team label in the Cloudflare Access issuer.
    pub team: String,
    /// Audience that Cloudflare returns for the application.
    pub audience: String,
    /// Maximum assertion size. The default matches the 16 KiB HTTP header limit in Node.js.
    pub max_assertion_bytes: usize,
    /// Maximum size of the key set. The default uses the shared auth HTTP body limit.
    pub max_key_response_bytes: u64,
    /// Maximum age of the cached public keys.
    pub key_cache_ttl: Duration,
    /// Minimum wait between early refreshes for unrecognized key identifiers.
    pub key_refresh_interval: Duration,
}

impl AccessAssertionConfig {
    /// Use the default limits for the team's application.
    #[must_use]
    pub fn new(team: String, audience: String) -> Self {
        Self {
            team,
            audience,
            max_assertion_bytes: 16 * 1024,
            max_key_response_bytes: super::body::DEFAULT_MAX_ERROR_BODY as u64,
            key_cache_ttl: Duration::from_secs(3600),
            key_refresh_interval: Duration::from_secs(60),
        }
    }
}

/// A verifier with cached keys from the configured Cloudflare Access team.
pub struct AccessAssertionVerifier {
    config: AccessAssertionConfig,
    issuer: String,
    keys: JwksManager,
    last_early_refresh: Option<Instant>,
    ctx: Ctx,
}

impl AccessAssertionVerifier {
    /// Build a verifier for one application.
    ///
    /// # Errors
    /// Returns an error when the team, audience, or limits are invalid.
    pub fn new(
        config: AccessAssertionConfig,
        http: DynNetClient,
        ctx: Ctx,
    ) -> Result<Self, AuthError> {
        let team = &config.team;
        if team.is_empty()
            || team.starts_with('-')
            || team.ends_with('-')
            || !team
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
            || config.audience.trim().is_empty()
            || config.max_assertion_bytes == 0
            || config.max_key_response_bytes == 0
            || config.key_cache_ttl.is_zero()
            || config.key_refresh_interval.is_zero()
        {
            return Err(AuthError::Misconfigured(
                "invalid Access application settings".into(),
            ));
        }
        let issuer = format!("https://{team}.cloudflareaccess.com");
        let keys = JwksManager::with_client(
            http,
            format!("{issuer}/cdn-cgi/access/certs"),
            Some(config.key_cache_ttl),
            ctx.clone(),
        );
        Ok(Self {
            config,
            issuer,
            keys,
            last_early_refresh: None,
            ctx,
        })
    }

    /// Check the signed assertion that Access forwards for a human user.
    ///
    /// # Errors
    /// Returns an error for invalid assertions or unavailable keys.
    pub async fn verify(&mut self, token: &str) -> Result<Principal, AuthError> {
        Ok(self.verify_user(token).await?.principal)
    }

    /// Check a human assertion and return its signed email address.
    ///
    /// # Errors
    /// Returns an error when signature, issuer, audience, expiry, or human claims are invalid.
    pub async fn verify_user(&mut self, token: &str) -> Result<VerifiedAccessUser, AuthError> {
        if token.len() > self.config.max_assertion_bytes {
            return Err(invalid_assertion());
        }
        let header = Token::decode_metadata(token).map_err(|_| invalid_assertion())?;
        let kid = header.key_id().ok_or_else(invalid_assertion)?;
        if header.algorithm() != "RS256" {
            return Err(invalid_assertion());
        }
        let now = self.ctx.clock().now();
        let can_refresh = self
            .last_early_refresh
            .is_none_or(|last| now.duration_since(last) >= self.config.key_refresh_interval);
        let key = match self.keys.find_key(kid).await {
            Ok(key) => key,
            Err(JwksError::KeyNotFound(_)) if can_refresh => {
                self.last_early_refresh = Some(now);
                self.keys
                    .fetch()
                    .await
                    .map_err(|_| unavailable_keys())?
                    .find_by_kid(kid)
                    .ok_or_else(invalid_assertion)?
            }
            Err(JwksError::KeyNotFound(_)) => return Err(invalid_assertion()),
            Err(_) => return Err(unavailable_keys()),
        };
        if key.algorithm != "RS256" || key.use_ != "sig" {
            return Err(invalid_assertion());
        }
        let verifier = key
            .to_verifier(Some(&self.issuer), Some(&self.config.audience))
            .map_err(|_| unavailable_keys())?;
        let seconds = foundation_compact::time::unix_millis(self.ctx.clock().wall_now()) / 1000;
        let seconds = u64::try_from(seconds).map_err(|_| invalid_assertion())?;
        let claims = verifier
            .verify_at(token, seconds)
            .map_err(|_| invalid_assertion())?;
        let email = claims
            .custom
            .get("email")
            .and_then(serde_json::Value::as_str)
            .filter(|value| !value.trim().is_empty())
            .ok_or_else(invalid_assertion)?;
        let assertion_type = claims
            .custom
            .get("type")
            .and_then(serde_json::Value::as_str);
        if claims.sub.trim().is_empty()
            || claims.exp.timestamp() <= i64::try_from(seconds).unwrap_or(i64::MAX)
            || assertion_type != Some("app")
        {
            return Err(invalid_assertion());
        }
        Ok(VerifiedAccessUser {
            email: email.to_owned(),
            principal: Principal {
                subject: claims.sub,
                method: AuthMethod::Jwt { issuer: claims.iss },
                roles: Vec::new(),
            },
        })
    }
}

fn invalid_assertion() -> AuthError {
    AuthError::Invalid("invalid Access application assertion".into())
}

fn unavailable_keys() -> AuthError {
    AuthError::Unavailable("Access verification keys unavailable".into())
}
