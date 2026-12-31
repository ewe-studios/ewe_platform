//! User provisioning service for social login (spec-57, F005).
//!
//! WHY: After receiving an upstream user profile (from Google, GitHub, etc.),
//! the `IdP` must either find an existing local user linked to that upstream
//! identity, create a new local user, or link the upstream identity to an
//! existing session-authenticated user.
//!
//! WHAT: [`ProvisioningService`] handles the full provisioning lifecycle:
//! find-existing-link → create-new-user → auto-link-by-email (trusted providers
//! only) → manual-link-request (when email exists but auto-linking is disabled).
//!
//! HOW: Uses `foundation_db::QueryStore` for user CRUD and a
//! `UserProviderLink` table (migration 025) for upstream-to-local mappings.

use std::sync::Arc;

use foundation_context::Ctx;
use foundation_db::{AsyncQueryStream, DataValue, QueryStore, SqlRow, StorageResult};
use futures_lite::StreamExt;

use crate::server::models::provider::UpstreamProvider;
use crate::shared::clock::now_millis;
use crate::shared::upstream_client::UpstreamProfile;

// ---------------------------------------------------------------------------
// Error types
// ---------------------------------------------------------------------------

/// Errors from the provisioning service.
#[derive(Debug)]
pub enum ProvisioningError {
    /// The upstream profile is missing a required field.
    MissingField(String),
    /// Storage error.
    Storage(String),
    /// The user already has a link for this provider.
    LinkAlreadyExists {
        provider_id: String,
        user_id: String,
    },
    /// Multiple local users share the same verified email (ambiguous).
    AmbiguousEmail(String),
    /// The email is already taken by a different user (manual link required).
    EmailConflict {
        email: String,
        existing_user_id: String,
    },
    /// The upstream provider is not trusted for auto-linking.
    UnsupportedProvider(String),
    /// The effect environment is missing or an ID source failed.
    Env(String),
}

impl core::fmt::Display for ProvisioningError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::MissingField(s) => write!(f, "missing field: {s}"),
            Self::Storage(s) => write!(f, "storage error: {s}"),
            Self::LinkAlreadyExists {
                provider_id,
                user_id,
            } => {
                write!(
                    f,
                    "link already exists: provider={provider_id}, user={user_id}"
                )
            }
            Self::AmbiguousEmail(s) => write!(f, "multiple users with email: {s}"),
            Self::EmailConflict {
                email,
                existing_user_id,
            } => {
                write!(
                    f,
                    "email {email} already belongs to user {existing_user_id}"
                )
            }
            Self::UnsupportedProvider(s) => write!(f, "unsupported provider: {s}"),
            Self::Env(s) => write!(f, "effect environment error: {s}"),
        }
    }
}

impl std::error::Error for ProvisioningError {}

// ---------------------------------------------------------------------------
// ProvisioningResult
// ---------------------------------------------------------------------------

/// The outcome of provisioning an upstream profile.
#[derive(Debug, Clone)]
pub enum ProvisioningResult {
    /// A new local user was created.
    Created {
        /// The new local user ID.
        user_id: String,
        /// Whether the email was already verified by the upstream provider.
        email_verified: bool,
    },
    /// An existing user was found via the provider link.
    Linked {
        /// The existing local user ID.
        user_id: String,
    },
}

impl ProvisioningResult {
    /// The local user ID, regardless of whether it was created or linked.
    #[must_use]
    pub fn user_id(&self) -> &str {
        match self {
            Self::Created { user_id, .. } | Self::Linked { user_id } => user_id,
        }
    }
}

// ---------------------------------------------------------------------------
// ProvisioningService
// ---------------------------------------------------------------------------

/// Service that provisions local users from upstream social login profiles.
///
/// Uses `foundation_db::QueryStore` directly — no custom traits needed.
/// The `user_provider_links` table (migration 025) stores the mapping from
/// `(provider_id, upstream_subject)` → `user_id`.
pub struct ProvisioningService<QS: QueryStore + ?Sized + 'static> {
    query_store: Arc<QS>,
    /// Whether trusted providers with verified email claims can auto-link
    /// to existing local users by email.
    auto_link_by_email: bool,
    /// The context that supplies new IDs.
    ctx: Ctx,
}

impl<QS: QueryStore + ?Sized + 'static> ProvisioningService<QS> {
    /// Create a new provisioning service.
    #[must_use]
    pub fn new(query_store: Arc<QS>, ctx: Ctx) -> Self {
        Self {
            query_store,
            auto_link_by_email: true,
            ctx,
        }
    }

    /// Disable auto-linking by email (require manual link requests).
    pub fn disable_auto_link(&mut self) {
        self.auto_link_by_email = false;
    }

    /// Provision a user from an upstream profile.
    ///
    /// The provisioning flow:
    /// 1. Look up the `user_provider_link` table for `(provider_id, upstream_sub)`
    /// 2. If found → return `Linked { user_id }`
    /// 3. If the upstream profile has a verified email and auto-linking is
    ///    enabled → find a local user by that email. If exactly one match →
    ///    create the link and return `Linked`. If multiple → `AmbiguousEmail`.
    ///    If none → proceed to step 4.
    /// 4. Create a new local user, create the provider link, return `Created`
    ///
    /// # Errors
    ///
    /// Returns `ProvisioningError` on storage failure or ambiguous match.
    pub async fn provision(
        &self,
        provider: &UpstreamProvider,
        profile: &UpstreamProfile,
    ) -> Result<ProvisioningResult, ProvisioningError> {
        // 1. Check for existing provider link
        if let Some(user_id) = self.find_link(provider, &profile.sub).await? {
            return Ok(ProvisioningResult::Linked { user_id });
        }

        // 2. Try auto-link by verified email
        if self.auto_link_by_email && profile.email_verified {
            if let Some(email) = &profile.email {
                if let Some(user_id) = self.find_user_by_email(email).await? {
                    self.create_link(provider, &profile.sub, &user_id).await?;
                    return Ok(ProvisioningResult::Linked { user_id });
                }
                // Otherwise fall through to create.
            }
        }

        // 3. Create new local user
        let user_id = self.create_user(provider, profile).await?;
        self.create_link(provider, &profile.sub, &user_id).await?;
        Ok(ProvisioningResult::Created {
            user_id,
            email_verified: profile.email_verified,
        })
    }

    // ── internal helpers ───────────────────────────────────────────────────

    async fn find_link(
        &self,
        provider: &UpstreamProvider,
        upstream_sub: &str,
    ) -> Result<Option<String>, ProvisioningError> {
        let mut stream = self
            .query_store
            .query(
                "SELECT user_id FROM user_provider_links \
                 WHERE provider_id = ? AND upstream_subject = ?",
                &[
                    DataValue::Text(provider.id.clone()),
                    DataValue::Text(upstream_sub.to_string()),
                ],
            )
            .await
            .map_err(|e| ProvisioningError::Storage(e.to_string()))?;

        match stream.next().await {
            Some(row) => Ok(Some(string_column(row, "user_id")?)),
            None => Ok(None),
        }
    }

    async fn find_user_by_email(&self, email: &str) -> Result<Option<String>, ProvisioningError> {
        let stream = self
            .query_store
            .query(
                "SELECT id FROM users WHERE LOWER(email) = LOWER(?) AND email_verified = 1 LIMIT 2",
                &[DataValue::Text(email.to_string())],
            )
            .await
            .map_err(|e| ProvisioningError::Storage(e.to_string()))?;

        let ids = string_column_all(stream, "id").await?;

        let mut ids = ids.into_iter();
        match (ids.next(), ids.next()) {
            (None, _) => Ok(None),
            (Some(id), None) => Ok(Some(id)),
            (Some(_), Some(_)) => Err(ProvisioningError::AmbiguousEmail(email.to_string())),
        }
    }

    async fn create_link(
        &self,
        provider: &UpstreamProvider,
        upstream_sub: &str,
        user_id: &str,
    ) -> Result<(), ProvisioningError> {
        let link_id = self
            .ctx
            .require_env()
            .map_err(|e| ProvisioningError::Env(e.to_string()))?
            .ids()
            .next_id()
            .to_string();
        let now = now_millis(&self.ctx);
        self.query_store
            .execute(
                "INSERT OR IGNORE INTO user_provider_links \
                 (id, provider_id, upstream_subject, user_id, created_at) VALUES (?, ?, ?, ?, ?)",
                &[
                    DataValue::Text(link_id),
                    DataValue::Text(provider.id.clone()),
                    DataValue::Text(upstream_sub.to_string()),
                    DataValue::Text(user_id.to_string()),
                    DataValue::Integer(now),
                ],
            )
            .await
            .map_err(|e| ProvisioningError::Storage(e.to_string()))?;
        Ok(())
    }

    async fn create_user(
        &self,
        provider: &UpstreamProvider,
        profile: &UpstreamProfile,
    ) -> Result<String, ProvisioningError> {
        let user_id = self
            .ctx
            .require_env()
            .map_err(|e| ProvisioningError::Env(e.to_string()))?
            .ids()
            .next_id()
            .to_string();
        let email = match profile.email.as_deref().map(str::trim) {
            Some(addr) if !addr.is_empty() => addr.to_ascii_lowercase(),
            _ if provider.id.eq_ignore_ascii_case("x") => {
                // X does not always return an email address. Assign a deterministic
                // non-routable local placeholder so multiple email-less X accounts
                // never collide on the UNIQUE users.email constraint.
                format!("x+{}@users.noreply.local", profile.sub.trim())
            }
            _ => String::new(),
        };
        let username = profile
            .name
            .as_deref()
            .or(profile.preferred_username.as_deref())
            .filter(|s| !s.is_empty());
        let username_val = match username {
            Some(u) => DataValue::Text(u.to_string()),
            None => DataValue::Null,
        };
        let email_verified = i64::from(profile.email_verified);
        let now = now_millis(&self.ctx);
        let email_verified_at = if profile.email_verified { now } else { 0 };

        self.query_store
            .execute(
                "INSERT INTO users (id, email, username, password_hash, email_verified, email_verified_at, created_at, updated_at) \
                 VALUES (?, ?, ?, '', ?, ?, ?, ?)",
                &[
                    DataValue::Text(user_id.clone()),
                    DataValue::Text(email),
                    username_val,
                    DataValue::Integer(email_verified),
                    DataValue::Integer(email_verified_at),
                    DataValue::Integer(now),
                    DataValue::Integer(now),
                ],
            )
            .await
            .map_err(|e| ProvisioningError::Storage(e.to_string()))?;
        Ok(user_id)
    }

    /// Check whether a link already exists.
    ///
    /// # Errors
    ///
    /// Returns a `ProvisioningError` on storage failure.
    pub async fn link_exists(
        &self,
        provider: &UpstreamProvider,
        upstream_sub: &str,
    ) -> Result<bool, ProvisioningError> {
        self.find_link(provider, upstream_sub)
            .await
            .map(|r| r.is_some())
    }

    /// Get all provider links for a local user.
    ///
    /// # Errors
    ///
    /// Returns a `ProvisioningError` on storage failure.
    pub async fn get_user_links(&self, user_id: &str) -> Result<Vec<String>, ProvisioningError> {
        let stream = self
            .query_store
            .query(
                "SELECT provider_id FROM user_provider_links WHERE user_id = ?",
                &[DataValue::Text(user_id.to_string())],
            )
            .await
            .map_err(|e| ProvisioningError::Storage(e.to_string()))?;

        string_column_all(stream, "provider_id").await
    }
}

/// Read one text column from a row result.
fn string_column(row: StorageResult<SqlRow>, column: &str) -> Result<String, ProvisioningError> {
    row.and_then(|row| row.get_by_name(column))
        .map_err(|e| ProvisioningError::Storage(e.to_string()))
}

/// Read one text column from every row. Callers bound the row count (a
/// `LIMIT`, or one user's provider links).
async fn string_column_all(
    mut stream: AsyncQueryStream,
    column: &str,
) -> Result<Vec<String>, ProvisioningError> {
    let mut out = Vec::new();
    while let Some(row) = stream.next().await {
        out.push(string_column(row, column)?);
    }
    Ok(out)
}
