//! Tenant-to-tenant and tenant-to-central-administration account boundary enforcement.
//!
//! Each tenant application confirms accounts strictly within its own tenant.
//! A matching email address from an unlinked sign-in method never links or
//! grants access to an existing tenant account. A tenant session never grants
//! access to another tenant or to the central administration application.

use std::sync::Arc;

use derive_more::{Display, Error};
use foundation_context::Ctx;
use foundation_db::QueryStore;
use serde::{Deserialize, Serialize};
use tracing::{instrument, warn};

use crate::accept_company_invitation::{AccessDecision, IdentityProvider};
use crate::application_sign_in::{
    Account, AppSessionConfig, AppSignInMethod, AppSignInService, SignInOutcome,
    SqlAppSignInService,
};
use crate::company_access::{AccountId, TenantId};
use crate::ownership::UserId;
use crate::server::services::tenant_cedar::is_tenant_service_allowed;

/// Target application boundary checked during navigation or entry.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum App {
    /// Application belonging to a specific tenant.
    Tenant(TenantId),
    /// Central platform administration application.
    CentralAdministration,
}

/// Sign-in method presented when testing tenant account boundaries.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BoundarySignInMethod {
    /// Password linked to an existing tenant account.
    LinkedPassword {
        /// Plaintext password verified against the stored Argon2id hash.
        password: String,
    },
    /// Google `OpenID` Connect (OIDC) code linked to an existing tenant account.
    LinkedGoogle {
        /// External identity verification code.
        auth_code: String,
    },
    /// Unlinked external Google OIDC code that may report the same email address.
    UnlinkedGoogle {
        /// External identity verification code.
        auth_code: String,
    },
}

/// Outcome of signing in across an application boundary.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum BoundaryOutcome {
    /// Sign-in confirmed the local account in the target tenant.
    SignedIn(Account),
    /// Sign-in failed because no linked method confirmed the tenant account.
    Refused,
}

/// Errors returned by [`AppAccessService`].
#[derive(Debug, Display, Error, PartialEq, Eq)]
pub enum BoundaryError {
    /// Primary storage or Cedar policy evaluation failed.
    #[display("storage error: {_0}")]
    Storage(#[error(not(source))] String),
}

/// Production asynchronous interface for tenant and central administration boundaries.
#[async_trait::async_trait]
pub trait AppAccessService: Send + Sync {
    /// Sign in to `tenant` using `method`. Never auto-links on a matching email address.
    async fn sign_in(
        &self,
        tenant: &TenantId,
        user: &UserId,
        method: BoundarySignInMethod,
    ) -> Result<BoundaryOutcome, BoundaryError>;

    /// Evaluate whether a session for `(session_tenant, account)` may enter `app`.
    async fn enter_app(
        &self,
        session_tenant: &TenantId,
        account: &AccountId,
        app: App,
    ) -> Result<AccessDecision, BoundaryError>;
}

/// SQL and Cedar implementation of [`AppAccessService`].
pub struct SqlAppAccessService<QS: QueryStore + ?Sized + 'static> {
    store: Arc<QS>,
    identity_provider: Arc<dyn IdentityProvider>,
    ctx: Ctx,
    config: AppSessionConfig,
}

impl<QS: QueryStore + ?Sized + 'static> SqlAppAccessService<QS> {
    /// Create a SQL and Cedar application boundary service.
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
}

#[async_trait::async_trait]
impl<QS: QueryStore + ?Sized + 'static> AppAccessService for SqlAppAccessService<QS> {
    #[instrument(skip(self, method), fields(tenant = %tenant.as_str(), user = %user.as_str()))]
    async fn sign_in(
        &self,
        tenant: &TenantId,
        user: &UserId,
        method: BoundarySignInMethod,
    ) -> Result<BoundaryOutcome, BoundaryError> {
        let sign_in_service = SqlAppSignInService::new(
            Arc::clone(&self.store),
            Arc::clone(&self.identity_provider),
            self.ctx.clone(),
            self.config.clone(),
        );

        let app_method = match method {
            BoundarySignInMethod::LinkedPassword { password } => {
                AppSignInMethod::Linked { password }
            }
            BoundarySignInMethod::LinkedGoogle { auth_code }
            | BoundarySignInMethod::UnlinkedGoogle { auth_code } => {
                AppSignInMethod::Google { auth_code }
            }
        };

        let outcome = sign_in_service
            .sign_in(tenant, user, app_method)
            .await
            .map_err(|e| BoundaryError::Storage(e.to_string()))?;

        match outcome {
            SignInOutcome::SignedIn { account, .. } => Ok(BoundaryOutcome::SignedIn(account)),
            SignInOutcome::Refused => Ok(BoundaryOutcome::Refused),
        }
    }

    #[instrument(skip(self), fields(session_tenant = %session_tenant.as_str(), account = %account.as_str(), app = ?app))]
    async fn enter_app(
        &self,
        session_tenant: &TenantId,
        account: &AccountId,
        app: App,
    ) -> Result<AccessDecision, BoundaryError> {
        match app {
            App::CentralAdministration => {
                // A tenant session never grants access to central administration.
                warn!(
                    session_tenant = %session_tenant.as_str(),
                    account = %account.as_str(),
                    "denied central administration entry from tenant session"
                );
                Ok(AccessDecision::Denied)
            }
            App::Tenant(target_tenant) => {
                if target_tenant != *session_tenant {
                    warn!(
                        session_tenant = %session_tenant.as_str(),
                        target_tenant = %target_tenant.as_str(),
                        account = %account.as_str(),
                        "denied cross-tenant application entry"
                    );
                    return Ok(AccessDecision::Denied);
                }

                let allowed = is_tenant_service_allowed(
                    self.store.as_ref(),
                    &target_tenant,
                    account,
                    target_tenant.as_str(),
                )
                .await
                .map_err(BoundaryError::Storage)?;
                Ok(if allowed {
                    AccessDecision::Allowed
                } else {
                    AccessDecision::Denied
                })
            }
        }
    }
}
