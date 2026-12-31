//! Service that builds, signs, and publishes RFC 8417 Security Event Tokens (SETs).
//!
//! All timestamps and event identifiers come from the injected [`Ctx`].
//! Delivery sits behind [`SecurityEventPublisher`] so no global HTTP client
//! is called from core logic.

use std::sync::{Arc, Mutex};

use derive_more::{Display, Error};
use foundation_context::Ctx;
use tracing::{debug, warn};

use crate::shared::clock::now_seconds;
use crate::shared::secevent::{SecurityEventKind, SecurityEventSubject, SecurityEventToken};

use super::super::config::IdpConfig;

/// Error returned while creating or publishing a security event.
#[derive(Debug, Display, Error)]
pub enum SecurityEventError {
    /// Required effect environment is missing from the context.
    #[display("security event context error: {_0}")]
    Env(#[error(not(source))] String),
    /// Token signing failed.
    #[display("security event signing error: {_0}")]
    Signing(#[error(not(source))] String),
    /// Event publisher rejected or failed to deliver the event.
    #[display("security event publish error: {_0}")]
    Publish(#[error(not(source))] String),
}

/// Transport-agnostic sink for signed RFC 8417 SETs.
#[async_trait::async_trait]
pub trait SecurityEventPublisher: Send + Sync + 'static {
    /// Publish a signed SET and its decoded payload.
    async fn publish(
        &self,
        event: &SecurityEventToken,
        signed_jwt: &str,
    ) -> Result<(), SecurityEventError>;
}

/// In-memory publisher that stores emitted SETs for verification and tests.
#[derive(Debug, Default)]
pub struct InMemorySecurityEventPublisher {
    events: Mutex<Vec<(SecurityEventToken, String)>>,
}

impl InMemorySecurityEventPublisher {
    /// Create an empty publisher.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Return all published `(token, signed_jwt)` pairs.
    #[must_use]
    pub fn published(&self) -> Vec<(SecurityEventToken, String)> {
        self.events.lock().map_or_default(|guard| guard.clone())
    }
}

#[async_trait::async_trait]
impl SecurityEventPublisher for InMemorySecurityEventPublisher {
    async fn publish(
        &self,
        event: &SecurityEventToken,
        signed_jwt: &str,
    ) -> Result<(), SecurityEventError> {
        let mut guard = self
            .events
            .lock()
            .map_err(|_| SecurityEventError::Publish("publisher mutex poisoned".into()))?;
        guard.push((event.clone(), signed_jwt.to_string()));
        Ok(())
    }
}

/// Publisher that drops emitted events.
#[derive(Debug, Default)]
pub struct NoopSecurityEventPublisher;

#[async_trait::async_trait]
impl SecurityEventPublisher for NoopSecurityEventPublisher {
    async fn publish(
        &self,
        _event: &SecurityEventToken,
        _signed_jwt: &str,
    ) -> Result<(), SecurityEventError> {
        Ok(())
    }
}

/// Signs and publishes security events using the server signing key and [`Ctx`].
pub struct SecurityEventsService {
    config: Arc<IdpConfig>,
    publisher: Arc<dyn SecurityEventPublisher>,
    ctx: Ctx,
}

impl SecurityEventsService {
    /// Create a service over `config`, `publisher`, and `ctx`.
    #[must_use]
    pub fn new(
        config: Arc<IdpConfig>,
        publisher: Arc<dyn SecurityEventPublisher>,
        ctx: Ctx,
    ) -> Self {
        Self {
            config,
            publisher,
            ctx,
        }
    }

    /// Build, sign, and publish one SET for `subject_id`.
    ///
    /// # Errors
    ///
    /// Returns [`SecurityEventError`] when the context lacks an ID generator,
    /// signing fails, or the publisher returns an error.
    #[tracing::instrument(skip_all, fields(subject = %subject_id, audience = %audience))]
    pub async fn emit(
        &self,
        subject_id: &str,
        audience: &str,
        kind: SecurityEventKind,
    ) -> Result<(SecurityEventToken, String), SecurityEventError> {
        let env = self
            .ctx
            .require_env()
            .map_err(|e| SecurityEventError::Env(e.to_string()))?;
        let jti = env.ids().next_id().to_string();
        let iat = u64::try_from(now_seconds(&self.ctx)).unwrap_or(0);
        let subject = SecurityEventSubject::iss_sub(&self.config.issuer_url, subject_id);
        let event = SecurityEventToken::new(
            &self.config.issuer_url,
            audience,
            jti,
            iat,
            Some(subject),
            &kind,
        );
        let jwt = self
            .config
            .signing_key
            .sign_security_event(&event, Some("default"))
            .map_err(|e| SecurityEventError::Signing(e.to_string()))?;

        if let Err(err) = self.publisher.publish(&event, &jwt).await {
            warn!(error = %err, "failed to publish security event");
            return Err(err);
        }
        debug!(jti = %event.jti, "published security event token");
        Ok((event, jwt))
    }

    /// Emit an `account-disabled` event for `user_id`.
    ///
    /// # Errors
    ///
    /// Returns [`SecurityEventError`] if signing or delivery fails.
    pub async fn emit_account_disabled(
        &self,
        user_id: &str,
    ) -> Result<(SecurityEventToken, String), SecurityEventError> {
        self.emit(
            user_id,
            &self.config.issuer_url,
            SecurityEventKind::AccountDisabled,
        )
        .await
    }

    /// Emit an `identifier-changed` event for `user_id`.
    ///
    /// # Errors
    ///
    /// Returns [`SecurityEventError`] if signing or delivery fails.
    pub async fn emit_identifier_changed(
        &self,
        user_id: &str,
        new_value: Option<String>,
    ) -> Result<(SecurityEventToken, String), SecurityEventError> {
        self.emit(
            user_id,
            &self.config.issuer_url,
            SecurityEventKind::IdentifierChanged { new_value },
        )
        .await
    }
}
