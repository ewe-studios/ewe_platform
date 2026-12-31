//! Tenant invitation acceptance, sign-in setup, account activation, and tenant access checks.
//!
//! Accepting an invitation requires proof of control over the invited mailbox.
//! Acceptance creates an inactive membership with the exact invited role.
//! Completing sign-in setup links the chosen credential, activates the account,
//! and installs the role's Cedar policies.

use std::sync::Arc;

use derive_more::{Display, Error};
use foundation_context::Ctx;
use foundation_db::{DataValue, QueryStore};
use futures_lite::StreamExt;
use serde::{Deserialize, Serialize};
use tracing::{info, instrument, warn};

use crate::company_access::{AccountId, Role, SqlTenantRoleService, TenantId, TenantRoleService};
use crate::manage_company_members::{
    load_member_linked_methods, resolve_main_user_id, LinkedMethod, MemberError,
};
use crate::ownership::UserId;
use crate::server::models::client::hex_sha256;
use crate::server::services::tenant_cedar::{
    is_super_admin, is_tenant_service_allowed, sync_tenant_policies,
};
use crate::server::services::user_service::hash_password;
use crate::shared::clock::now_millis;
use crate::shared::constant_time_eq;

/// Unique identifier for a tenant invitation.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct InvitationId(String);

impl InvitationId {
    /// Construct an invitation identifier from text.
    #[must_use]
    pub fn new(id: &str) -> Self {
        Self(id.to_owned())
    }

    /// Return the identifier as a string slice.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl core::fmt::Display for InvitationId {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(&self.0)
    }
}

/// Target service identifier checked during access evaluation.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ServiceId(String);

impl ServiceId {
    /// Service identifier for the central administration application.
    pub const CENTRAL_ADMIN: &'static str = "central_administration";

    /// Construct a service identifier from text.
    #[must_use]
    pub fn new(id: &str) -> Self {
        Self(id.to_owned())
    }

    /// Construct the service identifier for a tenant application.
    #[must_use]
    pub fn for_tenant(tenant: &TenantId) -> Self {
        Self(tenant.as_str().to_owned())
    }

    /// Construct the service identifier for the central administration application.
    #[must_use]
    pub fn central_administration() -> Self {
        Self(Self::CENTRAL_ADMIN.to_owned())
    }

    /// Return the identifier as a string slice.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl core::fmt::Display for ServiceId {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(&self.0)
    }
}

/// Proof token delivered to the invited mailbox.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MailboxProof(String);

impl MailboxProof {
    /// Construct a mailbox proof from text.
    #[must_use]
    pub fn new(code: &str) -> Self {
        Self(code.to_owned())
    }

    /// Return the proof value as a string slice.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Plaintext password submitted when setting up username and password sign-in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Password(String);

impl Password {
    /// Construct a password value from text.
    #[must_use]
    pub fn new(secret: &str) -> Self {
        Self(secret.to_owned())
    }

    /// Return the password value as a string slice.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Lifecycle state of a tenant invitation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InvitationState {
    /// Invitation waits for mailbox proof and acceptance.
    Pending,
    /// Invitation has been accepted with valid mailbox proof.
    Accepted,
}

/// Activation state of a tenant account.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AccountState {
    /// Account exists but has not completed sign-in setup.
    Inactive,
    /// Account has completed sign-in setup and holds active membership.
    Active,
}

/// Sign-in method chosen during invited account activation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SignInMethod {
    /// Set a local password hashed with Argon2id.
    Password(Password),
    /// Link a verified Google `OpenID` Connect (OIDC) account using an authorization code.
    Google {
        /// External identity verification code.
        auth_code: String,
    },
    /// Link a verified external OAuth 2.0 or `OpenID` Connect (OIDC) provider account.
    External {
        /// Provider slug identifier (`"google"`, `"facebook"`, `"x"`).
        provider_id: String,
        /// Authorization code returned by the upstream provider.
        auth_code: String,
        /// Optional Proof Key for Code Exchange (PKCE) code verifier.
        code_verifier: Option<String>,
        /// Optional redirect URI bound to the authorization request.
        redirect_uri: Option<String>,
        /// Optional OIDC nonce expected in the upstream ID token.
        nonce: Option<String>,
    },
}

impl SignInMethod {
    /// Create a Google OIDC setup method with the supplied verification code.
    #[must_use]
    pub fn google(auth_code: impl Into<String>) -> Self {
        Self::Google {
            auth_code: auth_code.into(),
        }
    }

    /// Create an external provider setup method for Google, Facebook, or X.
    #[must_use]
    pub fn external(
        provider_id: impl Into<String>,
        auth_code: impl Into<String>,
        code_verifier: Option<String>,
        redirect_uri: Option<String>,
        nonce: Option<String>,
    ) -> Self {
        Self::External {
            provider_id: provider_id.into(),
            auth_code: auth_code.into(),
            code_verifier,
            redirect_uri,
            nonce,
        }
    }

    /// Create a Facebook OAuth 2.0 setup method.
    #[must_use]
    pub fn facebook(
        auth_code: impl Into<String>,
        code_verifier: Option<String>,
        redirect_uri: Option<String>,
    ) -> Self {
        Self::external("facebook", auth_code, code_verifier, redirect_uri, None)
    }

    /// Create an X OAuth 2.0 setup method with PKCE code verifier.
    #[must_use]
    pub fn x(
        auth_code: impl Into<String>,
        code_verifier: Option<String>,
        redirect_uri: Option<String>,
    ) -> Self {
        Self::external("x", auth_code, code_verifier, redirect_uri, None)
    }
}

/// Access decision returned by Cedar authorization checks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AccessDecision {
    /// Cedar permits the requested access.
    Allowed,
    /// Cedar or boundary enforcement denies the requested access.
    Denied,
}

/// Verified external Google identity returned by [`IdentityProvider`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GoogleIdentity {
    /// Stable provider subject identifier (`sub`).
    pub subject: String,
    /// Current email address reported by Google.
    pub email: String,
}

/// External `OpenID` Connect (OIDC) and OAuth 2.0 identity provider verification port.
#[async_trait::async_trait]
pub trait IdentityProvider: Send + Sync {
    /// Verify an authorization code and return the confirmed Google identity, if valid.
    async fn verify(&self, code: &str) -> Option<GoogleIdentity>;

    /// Verify an authorization code against a named upstream provider (`google`, `facebook`, `x`).
    ///
    /// Default delegates `"google"` to [`verify`](Self::verify) and denies all other providers.
    async fn verify_provider(
        &self,
        provider_id: &str,
        code: &str,
        _code_verifier: Option<&str>,
        _redirect_uri: Option<&str>,
        _nonce: Option<&str>,
    ) -> Option<GoogleIdentity> {
        if provider_id.eq_ignore_ascii_case("google") {
            self.verify(code).await
        } else {
            None
        }
    }
}

/// Default deny-all identity provider used when no external provider is configured.
pub struct NoopIdentityProvider;

#[async_trait::async_trait]
impl IdentityProvider for NoopIdentityProvider {
    async fn verify(&self, _code: &str) -> Option<GoogleIdentity> {
        None
    }
}

/// Errors returned by [`InvitationService`].
#[derive(Debug, Display, Error, PartialEq, Eq)]
pub enum InvitationError {
    /// Acceptance requires valid proof of control of the invited mailbox.
    #[display("mailbox proof is required")]
    MailboxProofRequired,
    /// The caller lacks authority for the requested action.
    #[display("not authorized")]
    NotAuthorized,
    /// The invitation or pending account is missing, expired, or in an invalid state.
    #[display("the invitation is invalid or expired")]
    InvalidInvitation,
    /// Primary storage, hashing, or Cedar evaluation failed.
    #[display("storage error: {_0}")]
    Storage(#[error(not(source))] String),
}

/// Production asynchronous interface for invitation acceptance and activation.
#[async_trait::async_trait]
pub trait InvitationService: Send + Sync {
    /// Verify mailbox proof, mark the invitation accepted, and create an inactive account.
    async fn accept_invitation(
        &self,
        invitation: &InvitationId,
        proof: &MailboxProof,
    ) -> Result<AccountId, InvitationError>;

    /// Request invitation acceptance with optional mailbox proof. Missing proof fails closed.
    async fn request_acceptance(
        &self,
        invitation: &InvitationId,
        proof: Option<&MailboxProof>,
    ) -> Result<AccountId, InvitationError>;

    /// Read the current state of an invitation.
    async fn invitation_state(
        &self,
        invitation: &InvitationId,
    ) -> Result<InvitationState, InvitationError>;

    /// Read the target role offered by an invitation.
    async fn invitation_role(&self, invitation: &InvitationId) -> Result<Role, InvitationError>;

    /// Read the activation state of a tenant account.
    async fn account_state(
        &self,
        tenant: &TenantId,
        account: &AccountId,
    ) -> Result<AccountState, InvitationError>;

    /// Return `true` when `account` holds an active `role` membership in `tenant`.
    async fn has_membership(
        &self,
        tenant: &TenantId,
        account: &AccountId,
        role: Role,
    ) -> Result<bool, InvitationError>;

    /// Complete sign-in setup, link the chosen method, activate membership, and install Cedar policies.
    async fn complete_sign_in_setup(
        &self,
        tenant: &TenantId,
        account: &AccountId,
        method: SignInMethod,
    ) -> Result<(), InvitationError>;

    /// Read linked sign-in methods for `member` inside `tenant` as an authorized administrator.
    async fn view_linked_methods(
        &self,
        tenant: &TenantId,
        actor: &AccountId,
        member: &AccountId,
    ) -> Result<Vec<LinkedMethod>, InvitationError>;

    /// Evaluate whether `account` in `tenant` may access `service`.
    async fn request_access(
        &self,
        tenant: &TenantId,
        account: &AccountId,
        service: &ServiceId,
    ) -> Result<AccessDecision, InvitationError>;

    /// Evaluate whether a main platform user holds central administration access.
    async fn request_central_admin_access(
        &self,
        actor: &UserId,
    ) -> Result<AccessDecision, InvitationError>;

    /// Suspend a tenant as `SuperAdmin`, forbidding tenant app access while preserving memberships.
    async fn suspend_tenant(
        &self,
        actor: &AccountId,
        tenant: &TenantId,
    ) -> Result<(), InvitationError>;
}

/// SQL and Cedar implementation of [`InvitationService`].
pub struct SqlInvitationService<QS: QueryStore + ?Sized + 'static> {
    store: Arc<QS>,
    identity_provider: Arc<dyn IdentityProvider>,
    ctx: Ctx,
}

impl<QS: QueryStore + ?Sized + 'static> SqlInvitationService<QS> {
    /// Create a SQL and Cedar invitation service.
    #[must_use]
    pub fn new(store: Arc<QS>, identity_provider: Arc<dyn IdentityProvider>, ctx: Ctx) -> Self {
        Self {
            store,
            identity_provider,
            ctx,
        }
    }

    async fn ensure_user_for_email(
        &self,
        email: &str,
        now: i64,
    ) -> Result<String, InvitationError> {
        let normalized = email.trim().to_ascii_lowercase();
        let mut stream = self
            .store
            .query(
                "SELECT id FROM users WHERE email = ?",
                &[DataValue::Text(normalized.clone())],
            )
            .await
            .map_err(|e| InvitationError::Storage(e.to_string()))?;

        if let Some(row) = stream.next().await {
            let row = row.map_err(|e| InvitationError::Storage(e.to_string()))?;
            let id: String = row
                .get_by_name("id")
                .map_err(|e| InvitationError::Storage(e.to_string()))?;
            return Ok(id);
        }
        drop(stream);

        let env = self
            .ctx
            .require_env()
            .map_err(|e| InvitationError::Storage(e.to_string()))?;
        let user_id = env.ids().next_id().to_string();

        self.store
            .execute(
                "INSERT INTO users (id, email, username, password_hash, email_verified, email_verified_at, created_at, updated_at) \
                 VALUES (?, ?, NULL, NULL, 1, ?, ?, ?)",
                &[
                    DataValue::Text(user_id.clone()),
                    DataValue::Text(normalized),
                    DataValue::Integer(now),
                    DataValue::Integer(now),
                    DataValue::Integer(now),
                ],
            )
            .await
            .map_err(|e| InvitationError::Storage(e.to_string()))?;

        Ok(user_id)
    }

    async fn ensure_google_provider(&self, now: i64) -> Result<(), InvitationError> {
        self.store
            .execute(
                "INSERT INTO upstream_providers (id, name, provider_type, client_id, is_active, created_at, updated_at) \
                 VALUES ('google', 'Google', 'oidc', 'google-oidc', 1, ?, ?) \
                 ON CONFLICT(id) DO NOTHING",
                &[DataValue::Integer(now), DataValue::Integer(now)],
            )
            .await
            .map_err(|e| InvitationError::Storage(e.to_string()))?;
        Ok(())
    }
}

#[async_trait::async_trait]
impl<QS: QueryStore + ?Sized + 'static> InvitationService for SqlInvitationService<QS> {
    #[instrument(skip(self, proof), fields(invitation = %invitation.as_str()))]
    async fn accept_invitation(
        &self,
        invitation: &InvitationId,
        proof: &MailboxProof,
    ) -> Result<AccountId, InvitationError> {
        if proof.as_str().trim().is_empty() {
            return Err(InvitationError::MailboxProofRequired);
        }

        let mut stream = self
            .store
            .query(
                "SELECT tenant_id, recipient_email, target_role, state, proof_token_hash, expires_at \
                 FROM tenant_invitations WHERE id = ?",
                &[DataValue::Text(invitation.as_str().to_string())],
            )
            .await
            .map_err(|e| InvitationError::Storage(e.to_string()))?;

        let Some(row) = stream.next().await else {
            return Err(InvitationError::InvalidInvitation);
        };
        let row = row.map_err(|e| InvitationError::Storage(e.to_string()))?;
        let tenant_id: String = row
            .get_by_name("tenant_id")
            .map_err(|e| InvitationError::Storage(e.to_string()))?;
        let recipient_email: String = row
            .get_by_name("recipient_email")
            .map_err(|e| InvitationError::Storage(e.to_string()))?;
        let target_role_raw: String = row
            .get_by_name("target_role")
            .map_err(|e| InvitationError::Storage(e.to_string()))?;
        let state: String = row
            .get_by_name("state")
            .map_err(|e| InvitationError::Storage(e.to_string()))?;
        let proof_hash: String = row
            .get_by_name("proof_token_hash")
            .map_err(|e| InvitationError::Storage(e.to_string()))?;
        let expires_at: i64 = row
            .get_by_name("expires_at")
            .map_err(|e| InvitationError::Storage(e.to_string()))?;
        drop(stream);

        let now = now_millis(&self.ctx);
        if state != "pending" || expires_at <= now {
            return Err(InvitationError::InvalidInvitation);
        }

        let candidate_hash = hex_sha256(proof.as_str());
        if !constant_time_eq(proof_hash.as_bytes(), candidate_hash.as_bytes()) {
            warn!(invitation = %invitation.as_str(), "rejected invitation acceptance with invalid mailbox proof");
            return Err(InvitationError::MailboxProofRequired);
        }

        let target_role = Role::from_db_str(&target_role_raw)
            .filter(|r| *r != Role::TenantOwner)
            .ok_or(InvitationError::InvalidInvitation)?;

        let main_user_id = self.ensure_user_for_email(&recipient_email, now).await?;
        let env = self
            .ctx
            .require_env()
            .map_err(|e| InvitationError::Storage(e.to_string()))?;
        let local_account_id = AccountId::new(&env.ids().next_id().to_string());

        let statements = vec![
            (
                "UPDATE tenant_invitations SET state = 'accepted', account_id = ?, accepted_at = ? \
                 WHERE id = ? AND state = 'pending'"
                    .to_string(),
                vec![
                    DataValue::Text(local_account_id.as_str().to_string()),
                    DataValue::Integer(now),
                    DataValue::Text(invitation.as_str().to_string()),
                ],
            ),
            (
                "INSERT INTO tenant_user_links (main_user_id, tenant_id, local_account_id, created_at) \
                 VALUES (?, ?, ?, ?)"
                    .to_string(),
                vec![
                    DataValue::Text(main_user_id),
                    DataValue::Text(tenant_id.clone()),
                    DataValue::Text(local_account_id.as_str().to_string()),
                    DataValue::Integer(now),
                ],
            ),
            (
                "INSERT INTO tenant_memberships (tenant_id, account_id, email, role, state, created_at, updated_at) \
                 VALUES (?, ?, ?, ?, 'inactive', ?, ?)"
                    .to_string(),
                vec![
                    DataValue::Text(tenant_id.clone()),
                    DataValue::Text(local_account_id.as_str().to_string()),
                    DataValue::Text(recipient_email),
                    DataValue::Text(target_role.as_db_str().to_string()),
                    DataValue::Integer(now),
                    DataValue::Integer(now),
                ],
            ),
        ];

        self.store
            .execute_batch_statements(&statements)
            .await
            .map_err(|e| InvitationError::Storage(e.to_string()))?;

        info!(
            tenant = %tenant_id,
            invitation = %invitation.as_str(),
            account = %local_account_id.as_str(),
            role = ?target_role,
            "accepted invitation with inactive membership pending sign-in setup"
        );
        Ok(local_account_id)
    }

    async fn request_acceptance(
        &self,
        invitation: &InvitationId,
        proof: Option<&MailboxProof>,
    ) -> Result<AccountId, InvitationError> {
        let Some(proof) = proof else {
            return Err(InvitationError::MailboxProofRequired);
        };
        self.accept_invitation(invitation, proof).await
    }

    async fn invitation_state(
        &self,
        invitation: &InvitationId,
    ) -> Result<InvitationState, InvitationError> {
        let mut stream = self
            .store
            .query(
                "SELECT state FROM tenant_invitations WHERE id = ?",
                &[DataValue::Text(invitation.as_str().to_string())],
            )
            .await
            .map_err(|e| InvitationError::Storage(e.to_string()))?;

        match stream.next().await {
            Some(Ok(row)) => {
                let state: String = row
                    .get_by_name("state")
                    .map_err(|e| InvitationError::Storage(e.to_string()))?;
                match state.as_str() {
                    "pending" => Ok(InvitationState::Pending),
                    "accepted" => Ok(InvitationState::Accepted),
                    other => Err(InvitationError::Storage(format!(
                        "unknown invitation state: {other}"
                    ))),
                }
            }
            Some(Err(e)) => Err(InvitationError::Storage(e.to_string())),
            None => Err(InvitationError::InvalidInvitation),
        }
    }

    async fn invitation_role(&self, invitation: &InvitationId) -> Result<Role, InvitationError> {
        let mut stream = self
            .store
            .query(
                "SELECT target_role FROM tenant_invitations WHERE id = ?",
                &[DataValue::Text(invitation.as_str().to_string())],
            )
            .await
            .map_err(|e| InvitationError::Storage(e.to_string()))?;

        match stream.next().await {
            Some(Ok(row)) => {
                let role_raw: String = row
                    .get_by_name("target_role")
                    .map_err(|e| InvitationError::Storage(e.to_string()))?;
                Role::from_db_str(&role_raw)
                    .ok_or_else(|| InvitationError::Storage(format!("unknown role: {role_raw}")))
            }
            Some(Err(e)) => Err(InvitationError::Storage(e.to_string())),
            None => Err(InvitationError::InvalidInvitation),
        }
    }

    async fn account_state(
        &self,
        tenant: &TenantId,
        account: &AccountId,
    ) -> Result<AccountState, InvitationError> {
        let mut stream = self
            .store
            .query(
                "SELECT state FROM tenant_memberships WHERE tenant_id = ? AND account_id = ?",
                &[
                    DataValue::Text(tenant.as_str().to_string()),
                    DataValue::Text(account.as_str().to_string()),
                ],
            )
            .await
            .map_err(|e| InvitationError::Storage(e.to_string()))?;

        match stream.next().await {
            Some(Ok(row)) => {
                let state: String = row
                    .get_by_name("state")
                    .map_err(|e| InvitationError::Storage(e.to_string()))?;
                match state.as_str() {
                    "active" => Ok(AccountState::Active),
                    "inactive" => Ok(AccountState::Inactive),
                    other => Err(InvitationError::Storage(format!(
                        "unknown account state: {other}"
                    ))),
                }
            }
            Some(Err(e)) => Err(InvitationError::Storage(e.to_string())),
            None => Ok(AccountState::Inactive),
        }
    }

    async fn has_membership(
        &self,
        tenant: &TenantId,
        account: &AccountId,
        role: Role,
    ) -> Result<bool, InvitationError> {
        let mut stream = self
            .store
            .query(
                "SELECT role, state FROM tenant_memberships WHERE tenant_id = ? AND account_id = ?",
                &[
                    DataValue::Text(tenant.as_str().to_string()),
                    DataValue::Text(account.as_str().to_string()),
                ],
            )
            .await
            .map_err(|e| InvitationError::Storage(e.to_string()))?;

        match stream.next().await {
            Some(Ok(row)) => {
                let role_raw: String = row
                    .get_by_name("role")
                    .map_err(|e| InvitationError::Storage(e.to_string()))?;
                let state: String = row
                    .get_by_name("state")
                    .map_err(|e| InvitationError::Storage(e.to_string()))?;
                Ok(state == "active" && Role::from_db_str(&role_raw) == Some(role))
            }
            Some(Err(e)) => Err(InvitationError::Storage(e.to_string())),
            None => Ok(false),
        }
    }

    #[instrument(skip(self, method), fields(tenant = %tenant.as_str(), account = %account.as_str()))]
    async fn complete_sign_in_setup(
        &self,
        tenant: &TenantId,
        account: &AccountId,
        method: SignInMethod,
    ) -> Result<(), InvitationError> {
        let state = self.account_state(tenant, account).await?;
        if state != AccountState::Inactive {
            return Err(InvitationError::InvalidInvitation);
        }

        // Verify the inactive membership row actually exists.
        let mut check_stream = self
            .store
            .query(
                "SELECT role FROM tenant_memberships WHERE tenant_id = ? AND account_id = ? AND state = 'inactive'",
                &[
                    DataValue::Text(tenant.as_str().to_string()),
                    DataValue::Text(account.as_str().to_string()),
                ],
            )
            .await
            .map_err(|e| InvitationError::Storage(e.to_string()))?;
        let exists = check_stream
            .next()
            .await
            .transpose()
            .map_err(|e| InvitationError::Storage(e.to_string()))?
            .is_some();
        drop(check_stream);
        if !exists {
            return Err(InvitationError::InvalidInvitation);
        }

        let main_user_id = resolve_main_user_id(self.store.as_ref(), tenant, account)
            .await
            .map_err(InvitationError::Storage)?;
        let now = now_millis(&self.ctx);

        match method {
            SignInMethod::Password(password) => {
                let password_hash = hash_password(password.as_str(), &self.ctx)
                    .map_err(|e| InvitationError::Storage(e.to_string()))?;
                self.store
                    .execute(
                        "UPDATE users SET password_hash = ?, updated_at = ? WHERE id = ?",
                        &[
                            DataValue::Text(password_hash),
                            DataValue::Integer(now),
                            DataValue::Text(main_user_id),
                        ],
                    )
                    .await
                    .map_err(|e| InvitationError::Storage(e.to_string()))?;
            }
            SignInMethod::Google { auth_code } => {
                let Some(identity) = self
                    .identity_provider
                    .verify_provider("google", &auth_code, None, None, None)
                    .await
                else {
                    warn!(tenant = %tenant.as_str(), account = %account.as_str(), "Google verification failed during setup");
                    return Err(InvitationError::NotAuthorized);
                };
                self.ensure_google_provider(now).await?;
                let env = self
                    .ctx
                    .require_env()
                    .map_err(|e| InvitationError::Storage(e.to_string()))?;
                let link_id = env.ids().next_id().to_string();
                self.store
                    .execute(
                        "INSERT INTO user_provider_links \
                         (id, user_id, provider_id, upstream_subject, upstream_email, created_at, last_used_at) \
                         VALUES (?, ?, 'google', ?, ?, ?, ?)",
                        &[
                            DataValue::Text(link_id),
                            DataValue::Text(main_user_id),
                            DataValue::Text(identity.subject),
                            DataValue::Text(identity.email.trim().to_ascii_lowercase()),
                            DataValue::Integer(now),
                            DataValue::Integer(now),
                        ],
                    )
                    .await
                    .map_err(|e| InvitationError::Storage(e.to_string()))?;
            }
            SignInMethod::External {
                provider_id,
                auth_code,
                code_verifier,
                redirect_uri,
                nonce,
            } => {
                let normalized_provider = provider_id.trim().to_ascii_lowercase();
                if normalized_provider.is_empty() {
                    return Err(InvitationError::NotAuthorized);
                }
                let Some(identity) = self
                    .identity_provider
                    .verify_provider(
                        &normalized_provider,
                        &auth_code,
                        code_verifier.as_deref(),
                        redirect_uri.as_deref(),
                        nonce.as_deref(),
                    )
                    .await
                else {
                    warn!(
                        tenant = %tenant.as_str(),
                        account = %account.as_str(),
                        provider = %normalized_provider,
                        "external provider verification failed during invitation setup"
                    );
                    return Err(InvitationError::NotAuthorized);
                };
                let stored_provider_id = if normalized_provider == "twitter" {
                    "x".to_string()
                } else {
                    normalized_provider
                };
                let env = self
                    .ctx
                    .require_env()
                    .map_err(|e| InvitationError::Storage(e.to_string()))?;
                let link_id = env.ids().next_id().to_string();
                self.store
                    .execute(
                        "INSERT INTO user_provider_links \
                         (id, user_id, provider_id, upstream_subject, upstream_email, created_at, last_used_at) \
                         VALUES (?, ?, ?, ?, ?, ?, ?)",
                        &[
                            DataValue::Text(link_id),
                            DataValue::Text(main_user_id),
                            DataValue::Text(stored_provider_id),
                            DataValue::Text(identity.subject),
                            DataValue::Text(identity.email.trim().to_ascii_lowercase()),
                            DataValue::Integer(now),
                            DataValue::Integer(now),
                        ],
                    )
                    .await
                    .map_err(|e| InvitationError::Storage(e.to_string()))?;
            }
        }

        self.store
            .execute(
                "UPDATE tenant_memberships SET state = 'active', updated_at = ? \
                 WHERE tenant_id = ? AND account_id = ? AND state = 'inactive'",
                &[
                    DataValue::Integer(now),
                    DataValue::Text(tenant.as_str().to_string()),
                    DataValue::Text(account.as_str().to_string()),
                ],
            )
            .await
            .map_err(|e| InvitationError::Storage(e.to_string()))?;

        sync_tenant_policies(self.store.as_ref(), tenant, &now.to_string())
            .await
            .map_err(InvitationError::Storage)?;

        info!(tenant = %tenant.as_str(), account = %account.as_str(), "activated invited tenant account");
        Ok(())
    }

    async fn view_linked_methods(
        &self,
        tenant: &TenantId,
        actor: &AccountId,
        member: &AccountId,
    ) -> Result<Vec<LinkedMethod>, InvitationError> {
        load_member_linked_methods(self.store.as_ref(), tenant, actor, member)
            .await
            .map_err(|e| match e {
                MemberError::NotAuthorized | MemberError::InvalidRole => {
                    InvitationError::NotAuthorized
                }
                MemberError::Storage(msg) => InvitationError::Storage(msg),
            })
    }

    #[instrument(skip(self), fields(tenant = %tenant.as_str(), account = %account.as_str(), service = %service.as_str()))]
    async fn request_access(
        &self,
        tenant: &TenantId,
        account: &AccountId,
        service: &ServiceId,
    ) -> Result<AccessDecision, InvitationError> {
        // A tenant-scoped account never grants central administration access.
        if service.as_str() == ServiceId::CENTRAL_ADMIN {
            return Ok(AccessDecision::Denied);
        }

        // Cross-tenant requests evaluate against the target service's tenant boundary.
        if service.as_str() != tenant.as_str() {
            return Ok(AccessDecision::Denied);
        }

        let allowed =
            is_tenant_service_allowed(self.store.as_ref(), tenant, account, service.as_str())
                .await
                .map_err(InvitationError::Storage)?;
        Ok(if allowed {
            AccessDecision::Allowed
        } else {
            AccessDecision::Denied
        })
    }

    #[instrument(skip(self), fields(actor = %actor.as_str()))]
    async fn request_central_admin_access(
        &self,
        actor: &UserId,
    ) -> Result<AccessDecision, InvitationError> {
        let allowed = is_super_admin(self.store.as_ref(), actor.as_str())
            .await
            .map_err(InvitationError::Storage)?;
        Ok(if allowed {
            AccessDecision::Allowed
        } else {
            AccessDecision::Denied
        })
    }

    async fn suspend_tenant(
        &self,
        actor: &AccountId,
        tenant: &TenantId,
    ) -> Result<(), InvitationError> {
        let role_service = SqlTenantRoleService::new(Arc::clone(&self.store), self.ctx.clone());
        role_service
            .suspend_tenant(actor, tenant)
            .await
            .map_err(|e| match e {
                crate::company_access::RoleError::NotAuthorized => InvitationError::NotAuthorized,
                other => InvitationError::Storage(other.to_string()),
            })
    }
}
