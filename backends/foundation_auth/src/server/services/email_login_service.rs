//! Passwordless email authentication service: magic links and email one-time
//! passwords (OTPs).
//!
//! WHY: Users need email-based sign-in that works across native and
//! WebAssembly (Wasm) hosts using an injected [`foundation_email::EmailSender`]
//! and primary Structured Query Language (SQL) storage.
//!
//! WHAT: Provides [`EmailLoginService`] with [`request_magic_link`],
//! [`verify_magic_link`], [`request_email_otp`], and [`verify_email_otp`].
//!
//! HOW: Tokens and OTP codes are generated from the injected context entropy
//! source, hashed with Secure Hash Algorithm 256-bit (SHA-256) before storage,
//! and consumed atomically with single-use SQL updates.
//!
//! [`request_magic_link`]: EmailLoginService::request_magic_link
//! [`verify_magic_link`]: EmailLoginService::verify_magic_link
//! [`request_email_otp`]: EmailLoginService::request_email_otp
//! [`verify_email_otp`]: EmailLoginService::verify_email_otp

use std::sync::Arc;

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine as _;
use foundation_context::Ctx;
use foundation_db::QueryStore;
use foundation_email::{EmailAddress, EmailMessage, EmailSender};
use tracing::{debug, info, instrument, warn};

use crate::server::config::IdpConfig;
use crate::server::models::client::hex_sha256;
use crate::server::models::User;
use crate::server::storage::{self, EmailOtpRecord, MagicLinkRecord, StorageOpError};
use crate::shared::clock::now_millis;
use crate::shared::constant_time_eq;

/// Database type tag for sign-in email one-time passwords (OTPs).
const EMAIL_OTP_TYPE_LOGIN: &str = "login";

/// Errors returned by [`EmailLoginService`].
#[derive(Debug)]
pub enum EmailLoginError {
    /// Required request data is missing or malformed.
    InvalidInput(String),
    /// Email delivery is not configured or the provider failed.
    EmailUnavailable(String),
    /// Token or OTP is invalid, expired, or already consumed.
    InvalidOrExpired,
    /// The OTP reached its maximum failed verification attempts.
    MaxAttemptsExceeded(i64),
    /// The user account is disabled or deleted.
    AccountDisabled,
    /// The user account is temporarily locked until the timestamp in milliseconds.
    AccountLocked(i64),
    /// Storage or injected context operation failed.
    Internal(String),
}

impl core::fmt::Display for EmailLoginError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::InvalidInput(msg) => write!(f, "invalid input: {msg}"),
            Self::EmailUnavailable(msg) => write!(f, "email service unavailable: {msg}"),
            Self::InvalidOrExpired => write!(f, "invalid or expired token or code"),
            Self::MaxAttemptsExceeded(ts) => {
                write!(f, "maximum verification attempts exceeded until {ts}")
            }
            Self::AccountDisabled => write!(f, "account is disabled or deleted"),
            Self::AccountLocked(ts) => write!(f, "account locked until {ts}"),
            Self::Internal(msg) => write!(f, "internal error: {msg}"),
        }
    }
}

impl std::error::Error for EmailLoginError {}

impl From<StorageOpError> for EmailLoginError {
    fn from(err: StorageOpError) -> Self {
        Self::Internal(err.to_string())
    }
}

/// Service that issues and verifies magic links and email one-time passwords.
pub struct EmailLoginService {
    query_store: Arc<dyn QueryStore>,
    config: Arc<IdpConfig>,
    email_sender: Option<Arc<dyn EmailSender>>,
    ctx: Ctx,
}

impl EmailLoginService {
    /// Create a new service over primary SQL storage, config, optional email
    /// sender, and injected context.
    #[must_use]
    pub fn new(
        query_store: Arc<dyn QueryStore>,
        config: Arc<IdpConfig>,
        email_sender: Option<Arc<dyn EmailSender>>,
        ctx: Ctx,
    ) -> Self {
        Self {
            query_store,
            config,
            email_sender,
            ctx,
        }
    }

    /// Issue a single-use magic link for `email` and deliver it via email.
    ///
    /// Returns `Ok(())` without sending an email when the email address does
    /// not match an active user, which prevents account enumeration.
    ///
    /// # Errors
    ///
    /// Returns [`EmailLoginError::EmailUnavailable`] when no email sender is
    /// configured or delivery fails, [`EmailLoginError::InvalidInput`] for an
    /// empty email, or [`EmailLoginError::Internal`] on storage or context
    /// failure.
    #[instrument(skip_all)]
    pub async fn request_magic_link(
        &self,
        email: &str,
        ip_address: Option<&str>,
        user_agent: Option<&str>,
    ) -> Result<(), EmailLoginError> {
        let trimmed = email.trim();
        if trimmed.is_empty() {
            return Err(EmailLoginError::InvalidInput("email is required".into()));
        }

        let sender = self.email_sender.as_ref().ok_or_else(|| {
            warn!("magic link requested without configured EmailSender");
            EmailLoginError::EmailUnavailable("email sender is not configured".into())
        })?;

        let Some(user) = storage::find_user_by_email(self.query_store.as_ref(), trimmed).await?
        else {
            debug!("magic link requested for unknown email; returning generic success");
            return Ok(());
        };
        if user.is_deleted() || user.is_disabled() || user.is_locked(&self.ctx) {
            debug!("magic link requested for inactive or locked user; skipping delivery");
            return Ok(());
        }

        let env = self
            .ctx
            .require_env()
            .map_err(|e| EmailLoginError::Internal(e.to_string()))?;
        let mut raw_token = [0u8; 32];
        env.entropy()
            .fill(&mut raw_token)
            .map_err(|e| EmailLoginError::Internal(e.to_string()))?;
        let token = URL_SAFE_NO_PAD.encode(raw_token);
        let token_hash = hex_sha256(&token);

        let now = now_millis(&self.ctx);
        let ttl_ms = i64::try_from(self.config.magic_link_ttl_seconds)
            .unwrap_or(i64::MAX / 1000)
            .saturating_mul(1000);
        let record = MagicLinkRecord {
            id: env.ids().next_id().to_string(),
            email: user.email.clone(),
            token_hash,
            expires_at: now.saturating_add(ttl_ms),
            created_at: now,
            consumed_at: None,
            ip_address: ip_address.map(String::from),
            user_agent: user_agent.map(String::from),
        };

        storage::store_magic_link(self.query_store.as_ref(), &record).await?;

        let base_url = self.config.effective_magic_link_base_url();
        let verify_url = format!(
            "{base_url}/auth/v1/magic-link/verify?token={}",
            urlencoding::encode(&token)
        );
        let ttl_minutes = self.config.magic_link_ttl_seconds.div_ceil(60);
        let message = EmailMessage::new(
            EmailAddress::new(self.config.effective_email_from()),
            [EmailAddress::new(user.email.clone())],
            "Your sign-in link",
        )
        .with_text(format!(
            "Use this link to sign in (valid for {ttl_minutes} minutes):\n\n{verify_url}\n"
        ))
        .with_html(format!(
            "<p>Use this link to sign in (valid for {ttl_minutes} minutes):</p>\
             <p><a href=\"{verify_url}\">Sign in</a></p>"
        ));

        sender.send(&message, &self.ctx).await.map_err(|e| {
            warn!(error = %e, "magic link email delivery failed");
            EmailLoginError::EmailUnavailable(format!("email delivery failed: {e}"))
        })?;

        info!(user_id = %user.id, "sent magic link email");
        Ok(())
    }

    /// Verify and atomically consume a magic link token.
    ///
    /// Checks that the matching user exists and is active in primary SQL
    /// storage before returning the user record.
    ///
    /// # Errors
    ///
    /// Returns [`EmailLoginError::InvalidInput`] for an empty token,
    /// [`EmailLoginError::InvalidOrExpired`] if the token is missing, expired,
    /// or already used, [`EmailLoginError::AccountDisabled`] or
    /// [`EmailLoginError::AccountLocked`] if the user cannot sign in, or
    /// [`EmailLoginError::Internal`] on storage failure.
    #[instrument(skip_all)]
    pub async fn verify_magic_link(&self, token: &str) -> Result<User, EmailLoginError> {
        let trimmed = token.trim();
        if trimmed.is_empty() {
            return Err(EmailLoginError::InvalidInput("token is required".into()));
        }

        let token_hash = hex_sha256(trimmed);
        let now = now_millis(&self.ctx);
        let Some(email) =
            storage::consume_magic_link(self.query_store.as_ref(), &token_hash, now).await?
        else {
            debug!("magic link verification failed: invalid, expired, or already consumed");
            return Err(EmailLoginError::InvalidOrExpired);
        };

        let Some(user) = storage::find_user_by_email(self.query_store.as_ref(), &email).await?
        else {
            return Err(EmailLoginError::AccountDisabled);
        };
        check_user_active(&user, &self.ctx)?;
        info!(user_id = %user.id, "verified magic link sign-in");
        Ok(user)
    }

    /// Issue a single-use numeric email OTP for `email` and deliver it via
    /// email.
    ///
    /// Returns `Ok(())` without sending an email when the email address does
    /// not match an active user, which prevents account enumeration.
    ///
    /// # Errors
    ///
    /// Returns [`EmailLoginError::EmailUnavailable`] when no email sender is
    /// configured or delivery fails, [`EmailLoginError::InvalidInput`] for an
    /// empty email, or [`EmailLoginError::Internal`] on configuration, context,
    /// or storage failure.
    #[instrument(skip_all)]
    pub async fn request_email_otp(&self, email: &str) -> Result<(), EmailLoginError> {
        let trimmed = email.trim();
        if trimmed.is_empty() {
            return Err(EmailLoginError::InvalidInput("email is required".into()));
        }
        if self.config.email_otp_length == 0 {
            return Err(EmailLoginError::Internal(
                "email_otp_length must be greater than zero".into(),
            ));
        }

        let sender = self.email_sender.as_ref().ok_or_else(|| {
            warn!("email OTP requested without configured EmailSender");
            EmailLoginError::EmailUnavailable("email sender is not configured".into())
        })?;

        let Some(user) = storage::find_user_by_email(self.query_store.as_ref(), trimmed).await?
        else {
            debug!("email OTP requested for unknown email; returning generic success");
            return Ok(());
        };
        if user.is_deleted() || user.is_disabled() || user.is_locked(&self.ctx) {
            debug!("email OTP requested for inactive or locked user; skipping delivery");
            return Ok(());
        }

        let env = self
            .ctx
            .require_env()
            .map_err(|e| EmailLoginError::Internal(e.to_string()))?;
        let code = generate_numeric_otp(self.config.email_otp_length, env.entropy().as_ref())?;
        let otp_hash = hex_sha256(&code);

        let now = now_millis(&self.ctx);
        let ttl_ms = i64::try_from(self.config.email_otp_ttl_seconds)
            .unwrap_or(i64::MAX / 1000)
            .saturating_mul(1000);

        storage::invalidate_email_otps(
            self.query_store.as_ref(),
            &user.email,
            EMAIL_OTP_TYPE_LOGIN,
            now,
        )
        .await?;

        let record = EmailOtpRecord {
            id: env.ids().next_id().to_string(),
            email: user.email.clone(),
            otp_hash,
            otp_type: EMAIL_OTP_TYPE_LOGIN.to_string(),
            expires_at: now.saturating_add(ttl_ms),
            created_at: now,
            consumed_at: None,
            attempts: 0,
        };
        storage::store_email_otp(self.query_store.as_ref(), &record).await?;

        let ttl_minutes = self.config.email_otp_ttl_seconds.div_ceil(60);
        let message = EmailMessage::new(
            EmailAddress::new(self.config.effective_email_from()),
            [EmailAddress::new(user.email.clone())],
            "Your sign-in verification code",
        )
        .with_text(format!(
            "Your verification code is: {code}\n\nThis code expires in {ttl_minutes} minutes.\n"
        ))
        .with_html(format!(
            "<p>Your verification code is: <strong>{code}</strong></p>\
             <p>This code expires in {ttl_minutes} minutes.</p>"
        ));

        sender.send(&message, &self.ctx).await.map_err(|e| {
            warn!(error = %e, "email OTP delivery failed");
            EmailLoginError::EmailUnavailable(format!("email delivery failed: {e}"))
        })?;

        info!(user_id = %user.id, "sent email OTP");
        Ok(())
    }

    /// Verify and atomically consume an email OTP for `email`.
    ///
    /// Increments the attempt counter on wrong codes, enforces
    /// `IdpConfig::email_otp_max_attempts`, and checks that the user is active
    /// in primary SQL storage.
    ///
    /// # Errors
    ///
    /// Returns [`EmailLoginError::InvalidInput`] for missing fields,
    /// [`EmailLoginError::MaxAttemptsExceeded`] when attempt limits are
    /// reached, [`EmailLoginError::InvalidOrExpired`] for a wrong, expired, or
    /// replayed code, [`EmailLoginError::AccountDisabled`] or
    /// [`EmailLoginError::AccountLocked`] for inactive users, or
    /// [`EmailLoginError::Internal`] on storage failure.
    #[instrument(skip_all)]
    pub async fn verify_email_otp(&self, email: &str, code: &str) -> Result<User, EmailLoginError> {
        let trimmed_email = email.trim();
        let trimmed_code = code.trim();
        if trimmed_email.is_empty() {
            return Err(EmailLoginError::InvalidInput("email is required".into()));
        }
        if trimmed_code.is_empty() {
            return Err(EmailLoginError::InvalidInput("code is required".into()));
        }

        let now = now_millis(&self.ctx);
        let Some(record) = storage::find_active_email_otp(
            self.query_store.as_ref(),
            trimmed_email,
            EMAIL_OTP_TYPE_LOGIN,
            now,
        )
        .await?
        else {
            debug!("email OTP verify failed: no active OTP found");
            return Err(EmailLoginError::InvalidOrExpired);
        };

        if record.attempts >= self.config.email_otp_max_attempts {
            warn!(otp_id = %record.id, "email OTP locked out after max attempts");
            return Err(EmailLoginError::MaxAttemptsExceeded(record.expires_at));
        }

        let candidate_hash = hex_sha256(trimmed_code);
        if !constant_time_eq(record.otp_hash.as_bytes(), candidate_hash.as_bytes()) {
            let attempts =
                storage::increment_email_otp_attempts(self.query_store.as_ref(), &record.id)
                    .await?;
            debug!(otp_id = %record.id, attempts, "email OTP code mismatch");
            if attempts >= self.config.email_otp_max_attempts {
                return Err(EmailLoginError::MaxAttemptsExceeded(record.expires_at));
            }
            return Err(EmailLoginError::InvalidOrExpired);
        }

        let consumed = storage::consume_email_otp(
            self.query_store.as_ref(),
            &record.id,
            &candidate_hash,
            self.config.email_otp_max_attempts,
            now,
        )
        .await?;
        if !consumed {
            debug!(otp_id = %record.id, "email OTP atomic consume failed");
            return Err(EmailLoginError::InvalidOrExpired);
        }

        let Some(user) =
            storage::find_user_by_email(self.query_store.as_ref(), &record.email).await?
        else {
            return Err(EmailLoginError::AccountDisabled);
        };
        check_user_active(&user, &self.ctx)?;
        info!(user_id = %user.id, "verified email OTP sign-in");
        Ok(user)
    }
}

/// Check that a user account is neither deleted, disabled, nor locked.
fn check_user_active(user: &User, ctx: &Ctx) -> Result<(), EmailLoginError> {
    if user.is_deleted() || user.is_disabled() {
        return Err(EmailLoginError::AccountDisabled);
    }
    if user.is_locked(ctx) {
        return Err(EmailLoginError::AccountLocked(
            user.locked_until.unwrap_or(0),
        ));
    }
    Ok(())
}

/// Generate a uniform decimal OTP string of `length` digits using rejection
/// sampling over the injected entropy source.
fn generate_numeric_otp(
    length: u32,
    entropy: &dyn foundation_context::env::EntropySource,
) -> Result<String, EmailLoginError> {
    let target = usize::try_from(length)
        .map_err(|_| EmailLoginError::Internal("email_otp_length out of range".into()))?;
    let mut digits = String::with_capacity(target);
    let mut buf = [0u8; 32];
    while digits.len() < target {
        entropy
            .fill(&mut buf)
            .map_err(|e| EmailLoginError::Internal(format!("entropy fill: {e}")))?;
        for byte in buf {
            // Reject 250..=255 so every digit 0..=9 has exact probability 25/250.
            if byte < 250 {
                let digit = char::from(b'0' + (byte % 10));
                digits.push(digit);
                if digits.len() == target {
                    break;
                }
            }
        }
    }
    Ok(digits)
}
