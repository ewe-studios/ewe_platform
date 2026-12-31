//! User entity for the `IdP` server.

use crate::server::config::IdpConfig;
use crate::shared::clock::now_millis;
use foundation_context::Ctx;
use serde::{Deserialize, Serialize};
use std::time::Duration;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: String,
    pub email: String,
    pub username: Option<String>,
    pub password_hash: Option<String>,
    pub email_verified: bool,
    pub email_verified_at: Option<i64>,
    pub created_at: i64,
    pub updated_at: i64,
    pub metadata: Option<serde_json::Value>,
    pub failed_login_attempts: u32,
    pub locked_until: Option<i64>,
    pub deleted_at: Option<i64>,
}

impl User {
    #[must_use]
    pub fn is_locked(&self, ctx: &Ctx) -> bool {
        self.locked_until
            .is_some_and(|until| now_millis(ctx) < until)
    }

    pub fn record_failed_attempt(
        &mut self,
        max_attempts: u32,
        lockout_duration: Duration,
        ctx: &Ctx,
    ) {
        self.failed_login_attempts += 1;
        if self.failed_login_attempts >= max_attempts {
            self.locked_until =
                Some(now_millis(ctx).saturating_add(
                    i64::try_from(lockout_duration.as_millis()).unwrap_or(i64::MAX),
                ));
        }
    }

    pub fn reset_failed_attempts(&mut self) {
        self.failed_login_attempts = 0;
        self.locked_until = None;
    }

    #[must_use]
    pub fn is_deleted(&self) -> bool {
        self.deleted_at.is_some()
    }

    /// Return the role string stored in `metadata["role"]`, if present.
    #[must_use]
    pub fn role(&self) -> Option<&str> {
        self.metadata
            .as_ref()
            .and_then(|m| m.get("role"))
            .and_then(serde_json::Value::as_str)
    }

    /// Return `true` when the user has the `admin` role or matches a bootstrap admin email.
    #[must_use]
    pub fn is_admin(&self, config: &IdpConfig) -> bool {
        self.role() == Some("admin") || config.is_bootstrap_admin(&self.email)
    }

    /// Return the disablement timestamp stored in `metadata["disabled_at"]`, if present.
    #[must_use]
    pub fn disabled_at(&self) -> Option<i64> {
        self.metadata
            .as_ref()
            .and_then(|m| m.get("disabled_at"))
            .and_then(serde_json::Value::as_i64)
    }

    /// Return `true` when the account is disabled via `metadata["disabled_at"]`.
    #[must_use]
    pub fn is_disabled(&self) -> bool {
        self.disabled_at().is_some()
    }

    /// Return `true` when the account is not deleted, not disabled, and not locked.
    #[must_use]
    pub fn is_active(&self, ctx: &Ctx) -> bool {
        !self.is_deleted() && !self.is_disabled() && !self.is_locked(ctx)
    }

    #[must_use]
    pub fn has_password(&self) -> bool {
        self.password_hash.is_some()
    }
}
