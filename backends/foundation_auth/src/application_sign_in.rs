//! Tenant application sign-in and report authorization backed by SQL and Cedar.
//!
//! Each application session identifies one confirmed account inside one tenant.
//! Reading a report after session expiry records the pending report and asks the
//! member to sign in again. Report reads evaluate Cedar policies and never
//! mutate permissions.

use std::sync::Arc;

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine as _;
use derive_more::{Display, Error};
use foundation_context::Ctx;
use foundation_db::{DataValue, QueryStore};
use futures_lite::StreamExt;
use serde::{Deserialize, Serialize};
use tracing::{debug, info, instrument, warn};

use crate::accept_company_invitation::IdentityProvider;
use crate::company_access::{AccountId, TenantId};
use crate::ownership::UserId;
use crate::server::services::tenant_cedar::{
    grant_report_permission, is_report_allowed, is_tenant_service_allowed,
};
use crate::server::services::user_service::verify_password;
use crate::shared::clock::now_millis;

/// Default lifetime of a tenant application session in seconds (8 hours).
///
/// Matches [`IdpConfig::session_ttl`](crate::server::IdpConfig::session_ttl).
pub const DEFAULT_APP_SESSION_TTL_SECONDS: u64 = 28_800;

/// Sign-in method presented to a tenant application.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AppSignInMethod {
    /// Linked local password credential for the tenant account.
    Linked {
        /// Plaintext password verified against the stored Argon2id hash.
        password: String,
    },
    /// Linked Google `OpenID` Connect (OIDC) account verified by stable subject.
    Google {
        /// External identity verification code.
        auth_code: String,
    },
    /// Proof that cannot confirm the tenant account.
    Unconfirmed,
}

/// Report resource protected by tenant Cedar policies.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Report {
    /// Sales report resource.
    Sales,
    /// Payroll report resource.
    Payroll,
}

impl Report {
    /// Return the Cedar entity identifier for this report.
    #[must_use]
    pub const fn as_cedar_id(self) -> &'static str {
        match self {
            Self::Sales => "sales",
            Self::Payroll => "payroll",
        }
    }

    /// Parse a Cedar entity identifier into a [`Report`].
    #[must_use]
    pub fn from_cedar_id(raw: &str) -> Option<Self> {
        match raw {
            "sales" => Some(Self::Sales),
            "payroll" => Some(Self::Payroll),
            _ => None,
        }
    }
}

/// One local account scoped to one tenant.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Account {
    /// Owning tenant identifier.
    pub tenant: TenantId,
    /// Local account identifier inside that tenant.
    pub id: AccountId,
}

/// Result of attempting to sign in to a tenant application.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SignInOutcome {
    /// Sign-in succeeded for the confirmed tenant account.
    SignedIn {
        /// Confirmed tenant-scoped account.
        account: Account,
        /// Pending report preserved across expiry, if any.
        requested_report: Option<Report>,
    },
    /// Sign-in failed because account confirmation failed.
    Refused,
}

/// Result of requesting a report in a tenant application.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReportOutcome {
    /// Cedar permitted reading the requested report.
    Report(Report),
    /// The application session is missing or expired.
    SignInRequired,
    /// The signed-in account lacks Cedar permission for the report.
    Denied,
}

/// Configuration for [`SqlAppSignInService`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppSessionConfig {
    /// Lifetime of a tenant application session in seconds.
    pub session_ttl_seconds: u64,
}

impl Default for AppSessionConfig {
    fn default() -> Self {
        Self {
            session_ttl_seconds: DEFAULT_APP_SESSION_TTL_SECONDS,
        }
    }
}

impl AppSessionConfig {
    /// Set the tenant application session lifetime in seconds.
    #[must_use]
    pub fn with_session_ttl_seconds(mut self, seconds: u64) -> Self {
        self.session_ttl_seconds = seconds;
        self
    }
}

/// Errors returned by [`AppSignInService`].
#[derive(Debug, Display, Error, PartialEq, Eq)]
pub enum AppSignInError {
    /// Primary storage, session serialization, or Cedar evaluation failed.
    #[display("storage error: {_0}")]
    Storage(#[error(not(source))] String),
}

/// Production asynchronous interface for tenant application sign-in and reports.
#[async_trait::async_trait]
pub trait AppSignInService: Send + Sync {
    /// Confirm the tenant account and create a tenant-scoped session.
    async fn sign_in(
        &self,
        tenant: &TenantId,
        user: &UserId,
        method: AppSignInMethod,
    ) -> Result<SignInOutcome, AppSignInError>;

    /// Attempt to read `report` using the active tenant session for `user`.
    async fn read_report(
        &self,
        tenant: &TenantId,
        user: &UserId,
        report: Report,
    ) -> Result<ReportOutcome, AppSignInError>;

    /// Evaluate Cedar policy for whether `account` may read `report`.
    async fn can_read_report(
        &self,
        account: &Account,
        report: Report,
    ) -> Result<bool, AppSignInError>;

    /// Grant Cedar permission for `account` to read `report`.
    async fn grant_report_access(
        &self,
        account: &Account,
        report: Report,
    ) -> Result<(), AppSignInError>;
}

#[derive(Debug, Serialize, Deserialize)]
struct AppSessionMetadata {
    tenant_id: String,
    account_id: String,
    #[serde(default)]
    pending_report: Option<Report>,
}

/// SQL and Cedar implementation of [`AppSignInService`].
pub struct SqlAppSignInService<QS: QueryStore + ?Sized + 'static> {
    store: Arc<QS>,
    identity_provider: Arc<dyn IdentityProvider>,
    ctx: Ctx,
    config: AppSessionConfig,
}

impl<QS: QueryStore + ?Sized + 'static> SqlAppSignInService<QS> {
    /// Create a SQL and Cedar tenant application sign-in service.
    #[must_use]
    pub fn new(
        store: Arc<QS>,
        identity_provider: Arc<dyn IdentityProvider>,
        ctx: Ctx,
        config: AppSessionConfig,
    ) -> Self {
        Self {
            store,
            identity_provider,
            ctx,
            config,
        }
    }

    async fn resolve_local_account(
        &self,
        main_user_id: &str,
        tenant: &TenantId,
    ) -> Result<Option<AccountId>, AppSignInError> {
        let mut stream = self
            .store
            .query(
                "SELECT local_account_id FROM tenant_user_links WHERE main_user_id = ? AND tenant_id = ?",
                &[
                    DataValue::Text(main_user_id.to_string()),
                    DataValue::Text(tenant.as_str().to_string()),
                ],
            )
            .await
            .map_err(|e| AppSignInError::Storage(e.to_string()))?;

        match stream.next().await {
            Some(Ok(row)) => {
                let id: String = row
                    .get_by_name("local_account_id")
                    .map_err(|e| AppSignInError::Storage(e.to_string()))?;
                Ok(Some(AccountId::new(&id)))
            }
            Some(Err(e)) => Err(AppSignInError::Storage(e.to_string())),
            None => Ok(None),
        }
    }

    async fn latest_tenant_session(
        &self,
        user: &UserId,
        tenant: &TenantId,
    ) -> Result<Option<(String, i64, AppSessionMetadata)>, AppSignInError> {
        let mut stream = self
            .store
            .query(
                "SELECT id, expires_at, metadata FROM sessions WHERE user_id = ? ORDER BY created_at DESC, id DESC",
                &[DataValue::Text(user.as_str().to_string())],
            )
            .await
            .map_err(|e| AppSignInError::Storage(e.to_string()))?;

        while let Some(row) = stream.next().await {
            let row = row.map_err(|e| AppSignInError::Storage(e.to_string()))?;
            let id: String = row
                .get_by_name("id")
                .map_err(|e| AppSignInError::Storage(e.to_string()))?;
            let expires_at: i64 = row
                .get_by_name("expires_at")
                .map_err(|e| AppSignInError::Storage(e.to_string()))?;
            let metadata_raw: Option<String> = row
                .get_by_name("metadata")
                .map_err(|e| AppSignInError::Storage(e.to_string()))?;
            let Some(json) = metadata_raw else {
                continue;
            };
            if let Ok(meta) = serde_json::from_str::<AppSessionMetadata>(&json) {
                if meta.tenant_id == tenant.as_str() {
                    return Ok(Some((id, expires_at, meta)));
                }
            }
        }
        Ok(None)
    }

    async fn verify_password_for_user(
        &self,
        main_user_id: &str,
        password: &str,
    ) -> Result<bool, AppSignInError> {
        let mut stream = self
            .store
            .query(
                "SELECT password_hash FROM users WHERE id = ?",
                &[DataValue::Text(main_user_id.to_string())],
            )
            .await
            .map_err(|e| AppSignInError::Storage(e.to_string()))?;

        let Some(row) = stream.next().await else {
            return Ok(false);
        };
        let row = row.map_err(|e| AppSignInError::Storage(e.to_string()))?;
        let hash: Option<String> = row
            .get_by_name("password_hash")
            .map_err(|e| AppSignInError::Storage(e.to_string()))?;
        let Some(hash) = hash.filter(|h| !h.is_empty()) else {
            return Ok(false);
        };
        verify_password(&hash, password).map_err(|e| AppSignInError::Storage(e.to_string()))
    }

    async fn find_user_by_google_subject(
        &self,
        subject: &str,
    ) -> Result<Option<(String, String)>, AppSignInError> {
        let mut stream = self
            .store
            .query(
                "SELECT id, user_id FROM user_provider_links WHERE provider_id = 'google' AND upstream_subject = ?",
                &[DataValue::Text(subject.to_string())],
            )
            .await
            .map_err(|e| AppSignInError::Storage(e.to_string()))?;

        match stream.next().await {
            Some(Ok(row)) => {
                let link_id: String = row
                    .get_by_name("id")
                    .map_err(|e| AppSignInError::Storage(e.to_string()))?;
                let user_id: String = row
                    .get_by_name("user_id")
                    .map_err(|e| AppSignInError::Storage(e.to_string()))?;
                Ok(Some((link_id, user_id)))
            }
            Some(Err(e)) => Err(AppSignInError::Storage(e.to_string())),
            None => Ok(None),
        }
    }

    async fn store_pending_report(
        &self,
        user: &UserId,
        tenant: &TenantId,
        report: Report,
        existing: Option<(String, AppSessionMetadata)>,
    ) -> Result<(), AppSignInError> {
        if let Some((session_id, mut meta)) = existing {
            meta.pending_report = Some(report);
            let json =
                serde_json::to_string(&meta).map_err(|e| AppSignInError::Storage(e.to_string()))?;
            self.store
                .execute(
                    "UPDATE sessions SET metadata = ? WHERE id = ?",
                    &[DataValue::Text(json), DataValue::Text(session_id)],
                )
                .await
                .map_err(|e| AppSignInError::Storage(e.to_string()))?;
            return Ok(());
        }

        // Create an expired placeholder session record if the user had no prior session row.
        let Some(local_account) = self.resolve_local_account(user.as_str(), tenant).await? else {
            return Ok(());
        };
        let env = self
            .ctx
            .require_env()
            .map_err(|e| AppSignInError::Storage(e.to_string()))?;
        let session_id = env.ids().next_id().to_string();
        let mut raw_token = [0u8; 24];
        env.entropy()
            .fill(&mut raw_token)
            .map_err(|e| AppSignInError::Storage(e.to_string()))?;
        let token = URL_SAFE_NO_PAD.encode(raw_token);
        let now = now_millis(&self.ctx);
        let meta = AppSessionMetadata {
            tenant_id: tenant.as_str().to_string(),
            account_id: local_account.as_str().to_string(),
            pending_report: Some(report),
        };
        let json =
            serde_json::to_string(&meta).map_err(|e| AppSignInError::Storage(e.to_string()))?;
        self.store
            .execute(
                "INSERT INTO sessions (id, user_id, token, expires_at, created_at, metadata) \
                 VALUES (?, ?, ?, ?, ?, ?)",
                &[
                    DataValue::Text(session_id),
                    DataValue::Text(user.as_str().to_string()),
                    DataValue::Text(token),
                    DataValue::Integer(now.saturating_sub(1)),
                    DataValue::Integer(now),
                    DataValue::Text(json),
                ],
            )
            .await
            .map_err(|e| AppSignInError::Storage(e.to_string()))?;
        Ok(())
    }
}

#[async_trait::async_trait]
impl<QS: QueryStore + ?Sized + 'static> AppSignInService for SqlAppSignInService<QS> {
    #[instrument(skip(self, method), fields(tenant = %tenant.as_str(), user = %user.as_str()))]
    async fn sign_in(
        &self,
        tenant: &TenantId,
        user: &UserId,
        method: AppSignInMethod,
    ) -> Result<SignInOutcome, AppSignInError> {
        let now = now_millis(&self.ctx);
        let confirmed_user_id = match method {
            AppSignInMethod::Unconfirmed => {
                debug!("refused unconfirmed sign-in attempt");
                return Ok(SignInOutcome::Refused);
            }
            AppSignInMethod::Linked { password } => {
                if !self
                    .verify_password_for_user(user.as_str(), &password)
                    .await?
                {
                    warn!(user = %user.as_str(), "refused tenant app sign-in with wrong password");
                    return Ok(SignInOutcome::Refused);
                }
                user.as_str().to_string()
            }
            AppSignInMethod::Google { auth_code } => {
                let Some(identity) = self.identity_provider.verify(&auth_code).await else {
                    warn!("refused tenant app sign-in: Google verification failed");
                    return Ok(SignInOutcome::Refused);
                };
                // Match strictly by stable provider subject, never by email address.
                let Some((link_id, linked_user_id)) =
                    self.find_user_by_google_subject(&identity.subject).await?
                else {
                    warn!("refused tenant app sign-in: Google subject is not linked");
                    return Ok(SignInOutcome::Refused);
                };
                self.store
                    .execute(
                        "UPDATE user_provider_links SET last_used_at = ? WHERE id = ?",
                        &[DataValue::Integer(now), DataValue::Text(link_id)],
                    )
                    .await
                    .map_err(|e| AppSignInError::Storage(e.to_string()))?;
                linked_user_id
            }
        };

        let Some(local_account) = self
            .resolve_local_account(&confirmed_user_id, tenant)
            .await?
        else {
            warn!(tenant = %tenant.as_str(), user = %confirmed_user_id, "refused sign-in: no account in tenant");
            return Ok(SignInOutcome::Refused);
        };

        let allowed =
            is_tenant_service_allowed(self.store.as_ref(), tenant, &local_account, tenant.as_str())
                .await
                .map_err(AppSignInError::Storage)?;
        if !allowed {
            warn!(tenant = %tenant.as_str(), account = %local_account.as_str(), "refused sign-in: Cedar denied tenant access");
            return Ok(SignInOutcome::Refused);
        }

        let confirmed_user = UserId::new(&confirmed_user_id);
        let prior = self.latest_tenant_session(&confirmed_user, tenant).await?;
        let pending_report = prior.as_ref().and_then(|(_, _, meta)| meta.pending_report);

        // Clear any pending report on the prior session before creating the fresh session.
        if let Some((old_id, _, mut old_meta)) = prior {
            if old_meta.pending_report.is_some() {
                old_meta.pending_report = None;
                let json = serde_json::to_string(&old_meta)
                    .map_err(|e| AppSignInError::Storage(e.to_string()))?;
                self.store
                    .execute(
                        "UPDATE sessions SET metadata = ? WHERE id = ?",
                        &[DataValue::Text(json), DataValue::Text(old_id)],
                    )
                    .await
                    .map_err(|e| AppSignInError::Storage(e.to_string()))?;
            }
        }

        let env = self
            .ctx
            .require_env()
            .map_err(|e| AppSignInError::Storage(e.to_string()))?;
        let session_id = env.ids().next_id().to_string();
        let mut raw_token = [0u8; 32];
        env.entropy()
            .fill(&mut raw_token)
            .map_err(|e| AppSignInError::Storage(e.to_string()))?;
        let token = URL_SAFE_NO_PAD.encode(raw_token);
        let ttl_ms = i64::try_from(self.config.session_ttl_seconds)
            .unwrap_or(i64::MAX / 1000)
            .saturating_mul(1000);
        let expires_at = now.saturating_add(ttl_ms);

        let meta = AppSessionMetadata {
            tenant_id: tenant.as_str().to_string(),
            account_id: local_account.as_str().to_string(),
            pending_report: None,
        };
        let meta_json =
            serde_json::to_string(&meta).map_err(|e| AppSignInError::Storage(e.to_string()))?;

        self.store
            .execute(
                "INSERT INTO sessions (id, user_id, token, expires_at, created_at, metadata, last_active_at) \
                 VALUES (?, ?, ?, ?, ?, ?, ?)",
                &[
                    DataValue::Text(session_id),
                    DataValue::Text(confirmed_user_id),
                    DataValue::Text(token),
                    DataValue::Integer(expires_at),
                    DataValue::Integer(now),
                    DataValue::Text(meta_json),
                    DataValue::Integer(now),
                ],
            )
            .await
            .map_err(|e| AppSignInError::Storage(e.to_string()))?;

        info!(
            tenant = %tenant.as_str(),
            account = %local_account.as_str(),
            pending_report = ?pending_report,
            "signed in tenant application account"
        );
        Ok(SignInOutcome::SignedIn {
            account: Account {
                tenant: tenant.clone(),
                id: local_account,
            },
            requested_report: pending_report,
        })
    }

    #[instrument(skip(self), fields(tenant = %tenant.as_str(), user = %user.as_str(), report = ?report))]
    async fn read_report(
        &self,
        tenant: &TenantId,
        user: &UserId,
        report: Report,
    ) -> Result<ReportOutcome, AppSignInError> {
        let now = now_millis(&self.ctx);
        let session = self.latest_tenant_session(user, tenant).await?;
        let Some((session_id, expires_at, meta)) = session else {
            self.store_pending_report(user, tenant, report, None)
                .await?;
            return Ok(ReportOutcome::SignInRequired);
        };

        if expires_at <= now {
            self.store_pending_report(user, tenant, report, Some((session_id, meta)))
                .await?;
            return Ok(ReportOutcome::SignInRequired);
        }

        let account = Account {
            tenant: tenant.clone(),
            id: AccountId::new(&meta.account_id),
        };
        let app_allowed =
            is_tenant_service_allowed(self.store.as_ref(), tenant, &account.id, tenant.as_str())
                .await
                .map_err(AppSignInError::Storage)?;
        if !app_allowed {
            return Ok(ReportOutcome::Denied);
        }

        let allowed = self.can_read_report(&account, report).await?;
        if allowed {
            Ok(ReportOutcome::Report(report))
        } else {
            Ok(ReportOutcome::Denied)
        }
    }

    async fn can_read_report(
        &self,
        account: &Account,
        report: Report,
    ) -> Result<bool, AppSignInError> {
        is_report_allowed(
            self.store.as_ref(),
            &account.tenant,
            &account.id,
            report.as_cedar_id(),
        )
        .await
        .map_err(AppSignInError::Storage)
    }

    async fn grant_report_access(
        &self,
        account: &Account,
        report: Report,
    ) -> Result<(), AppSignInError> {
        let now = now_millis(&self.ctx);
        grant_report_permission(
            self.store.as_ref(),
            &account.tenant,
            &account.id,
            report.as_cedar_id(),
            &now.to_string(),
        )
        .await
        .map_err(AppSignInError::Storage)
    }
}
