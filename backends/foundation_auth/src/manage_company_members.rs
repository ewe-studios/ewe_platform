//! Tenant member invitation and linked sign-in method inspection.
//!
//! Cedar policies govern whether an actor can invite a member or view linked
//! sign-in methods inside a selected tenant. Sending an invitation creates a
//! pending record and delivers an email without creating membership.

use std::sync::Arc;

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine as _;
use derive_more::{Display, Error};
use foundation_context::Ctx;
use foundation_db::{DataValue, QueryStore};
use foundation_email::{EmailAddress as DeliveryEmailAddress, EmailMessage, EmailSender};
use futures_lite::StreamExt;
use serde::{Deserialize, Serialize};
use tracing::{info, instrument, warn};

use crate::accept_company_invitation::{InvitationId, MailboxProof};
use crate::company_access::{AccountId, Role, TenantId};
use crate::server::models::client::hex_sha256;
use crate::server::services::tenant_cedar::is_tenant_action_allowed;
use crate::shared::clock::now_millis;

/// Default lifetime of a tenant invitation in seconds (24 hours).
pub const DEFAULT_INVITATION_TTL_SECONDS: u64 = 86_400;

/// Default sender address used for tenant invitation emails.
pub const DEFAULT_INVITATION_FROM_ADDRESS: &str = "noreply@localhost";

/// Normalized email address for a tenant member or invitation recipient.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct EmailAddress(String);

impl EmailAddress {
    /// Normalize and construct an email address.
    #[must_use]
    pub fn new(raw: &str) -> Self {
        Self(raw.trim().to_ascii_lowercase())
    }

    /// Return the normalized email address as a string slice.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl core::fmt::Display for EmailAddress {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(&self.0)
    }
}

/// Sign-in method linked to a tenant account.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LinkedMethod {
    /// Local username and password credential.
    UsernamePassword,
    /// Google `OpenID` Connect (OIDC) external identity link.
    Google,
    /// Facebook OAuth 2.0 external identity link.
    Facebook,
    /// X OAuth 2.0 external identity link.
    X,
}

/// Pending or accepted invitation record for one tenant.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Invitation {
    /// Unique invitation identifier.
    pub id: InvitationId,
    /// Tenant that issued the invitation.
    pub tenant: TenantId,
    /// Normalized recipient mailbox address.
    pub recipient: EmailAddress,
    /// Target role offered by the invitation.
    pub role: Role,
}

/// Invitation email content delivered to the recipient mailbox.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InvitationMail {
    /// Unique invitation identifier.
    pub invitation: InvitationId,
    /// Tenant that issued the invitation.
    pub tenant: TenantId,
    /// Recipient email address.
    pub recipient: EmailAddress,
    /// Target role offered by the invitation.
    pub role: Role,
    /// Mailbox proof token required to accept the invitation.
    pub proof: MailboxProof,
}

/// Configuration for [`SqlMemberManagementService`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InvitationConfig {
    /// Lifetime of a pending invitation in seconds.
    pub ttl_seconds: u64,
    /// Sender address placed on invitation emails.
    pub from_address: String,
}

impl Default for InvitationConfig {
    fn default() -> Self {
        Self {
            ttl_seconds: DEFAULT_INVITATION_TTL_SECONDS,
            from_address: DEFAULT_INVITATION_FROM_ADDRESS.to_string(),
        }
    }
}

impl InvitationConfig {
    /// Set the pending invitation lifetime in seconds.
    #[must_use]
    pub fn with_ttl_seconds(mut self, seconds: u64) -> Self {
        self.ttl_seconds = seconds;
        self
    }

    /// Set the sender email address for invitation messages.
    #[must_use]
    pub fn with_from_address(mut self, address: impl Into<String>) -> Self {
        self.from_address = address.into();
        self
    }
}

/// Errors returned by [`MemberManagementService`].
#[derive(Debug, Display, Error, PartialEq, Eq)]
pub enum MemberError {
    /// The caller lacks Cedar authority in this tenant for the requested action.
    #[display("not authorized")]
    NotAuthorized,
    /// The requested target role cannot be offered through an invitation.
    #[display("invalid invitation role")]
    InvalidRole,
    /// Primary storage or Cedar evaluation failed.
    #[display("storage error: {_0}")]
    Storage(#[error(not(source))] String),
}

/// Production asynchronous interface for inviting members and reading linked methods.
#[async_trait::async_trait]
pub trait MemberManagementService: Send + Sync {
    /// Issue an invitation for `recipient` in `tenant`. `None` selects [`Role::OrdinaryMember`].
    async fn invite_member(
        &self,
        tenant: &TenantId,
        actor: &AccountId,
        recipient: EmailAddress,
        role: Option<Role>,
    ) -> Result<Invitation, MemberError>;

    /// Read the sign-in methods linked to `member` inside `tenant`.
    async fn view_linked_methods(
        &self,
        tenant: &TenantId,
        actor: &AccountId,
        member: &AccountId,
    ) -> Result<Vec<LinkedMethod>, MemberError>;

    /// List invitations issued for `tenant`.
    async fn invitations(&self, tenant: &TenantId) -> Result<Vec<Invitation>, MemberError>;

    /// Return `true` when `account` holds an active `role` membership in `tenant`.
    async fn has_membership(
        &self,
        tenant: &TenantId,
        account: &AccountId,
        role: Role,
    ) -> Result<bool, MemberError>;
}

/// SQL, Cedar, and email implementation of [`MemberManagementService`].
pub struct SqlMemberManagementService<QS: QueryStore + ?Sized + 'static> {
    store: Arc<QS>,
    email_sender: Arc<dyn EmailSender>,
    ctx: Ctx,
    config: InvitationConfig,
}

impl<QS: QueryStore + ?Sized + 'static> SqlMemberManagementService<QS> {
    /// Create a SQL, Cedar, and email member management service.
    #[must_use]
    pub fn new(
        store: Arc<QS>,
        email_sender: Arc<dyn EmailSender>,
        ctx: Ctx,
        config: InvitationConfig,
    ) -> Self {
        Self {
            store,
            email_sender,
            ctx,
            config,
        }
    }
}

/// Read linked sign-in methods for `member` inside `tenant` without changing membership.
///
/// # Errors
///
/// Returns [`MemberError::NotAuthorized`] if Cedar denies `actor`, or
/// [`MemberError::Storage`] on storage failure.
pub async fn load_member_linked_methods<QS: QueryStore + ?Sized>(
    store: &QS,
    tenant: &TenantId,
    actor: &AccountId,
    member: &AccountId,
) -> Result<Vec<LinkedMethod>, MemberError> {
    let allowed = is_tenant_action_allowed(store, tenant, actor, "view_linked_methods")
        .await
        .map_err(MemberError::Storage)?;
    if !allowed {
        warn!(tenant = %tenant.as_str(), actor = %actor.as_str(), "denied linked method view");
        return Err(MemberError::NotAuthorized);
    }

    let main_user_id = resolve_main_user_id(store, tenant, member)
        .await
        .map_err(MemberError::Storage)?;

    let mut methods = Vec::new();

    // Check password credential on the backing user row.
    let mut user_stream = store
        .query(
            "SELECT password_hash FROM users WHERE id = ?",
            &[DataValue::Text(main_user_id.clone())],
        )
        .await
        .map_err(|e| MemberError::Storage(e.to_string()))?;

    if let Some(row) = user_stream.next().await {
        let row = row.map_err(|e| MemberError::Storage(e.to_string()))?;
        let hash: Option<String> = row
            .get_by_name("password_hash")
            .map_err(|e| MemberError::Storage(e.to_string()))?;
        if hash.as_deref().is_some_and(|h| !h.is_empty()) {
            methods.push(LinkedMethod::UsernamePassword);
        }
    }
    drop(user_stream);

    // Check external provider links on the backing user row.
    let mut link_stream = store
        .query(
            "SELECT provider_id FROM user_provider_links WHERE user_id = ?",
            &[DataValue::Text(main_user_id)],
        )
        .await
        .map_err(|e| MemberError::Storage(e.to_string()))?;

    while let Some(row) = link_stream.next().await {
        let row = row.map_err(|e| MemberError::Storage(e.to_string()))?;
        let provider_id: String = row
            .get_by_name("provider_id")
            .map_err(|e| MemberError::Storage(e.to_string()))?;
        let method = if provider_id.eq_ignore_ascii_case("google") {
            Some(LinkedMethod::Google)
        } else if provider_id.eq_ignore_ascii_case("facebook") {
            Some(LinkedMethod::Facebook)
        } else if provider_id.eq_ignore_ascii_case("x")
            || provider_id.eq_ignore_ascii_case("twitter")
        {
            Some(LinkedMethod::X)
        } else {
            None
        };
        if let Some(m) = method {
            if !methods.contains(&m) {
                methods.push(m);
            }
        }
    }

    Ok(methods)
}

/// Resolve the `users.id` backing `local_account` inside `tenant`.
///
/// Falls back to `local_account` when the account uses a direct main user identifier.
///
/// # Errors
///
/// Returns a storage error description if the SQL query fails.
pub async fn resolve_main_user_id<QS: QueryStore + ?Sized>(
    store: &QS,
    tenant: &TenantId,
    local_account: &AccountId,
) -> Result<String, String> {
    let mut stream = store
        .query(
            "SELECT main_user_id FROM tenant_user_links WHERE tenant_id = ? AND local_account_id = ?",
            &[
                DataValue::Text(tenant.as_str().to_string()),
                DataValue::Text(local_account.as_str().to_string()),
            ],
        )
        .await
        .map_err(|e| e.to_string())?;

    match stream.next().await {
        Some(Ok(row)) => row.get_by_name("main_user_id").map_err(|e| e.to_string()),
        Some(Err(e)) => Err(e.to_string()),
        None => Ok(local_account.as_str().to_string()),
    }
}

#[async_trait::async_trait]
impl<QS: QueryStore + ?Sized + 'static> MemberManagementService for SqlMemberManagementService<QS> {
    #[instrument(skip(self), fields(tenant = %tenant.as_str(), actor = %actor.as_str(), role = ?role))]
    async fn invite_member(
        &self,
        tenant: &TenantId,
        actor: &AccountId,
        recipient: EmailAddress,
        role: Option<Role>,
    ) -> Result<Invitation, MemberError> {
        let target_role = role.unwrap_or(Role::OrdinaryMember);
        let cedar_action = match target_role {
            Role::OrdinaryMember => "invite_member",
            Role::Administrator => "invite_admin",
            Role::TenantOwner => {
                warn!(tenant = %tenant.as_str(), actor = %actor.as_str(), "denied TenantOwner invitation");
                return Err(MemberError::NotAuthorized);
            }
        };

        let allowed = is_tenant_action_allowed(self.store.as_ref(), tenant, actor, cedar_action)
            .await
            .map_err(MemberError::Storage)?;
        if !allowed {
            warn!(tenant = %tenant.as_str(), actor = %actor.as_str(), action = cedar_action, "Cedar denied invitation");
            return Err(MemberError::NotAuthorized);
        }

        let env = self
            .ctx
            .require_env()
            .map_err(|e| MemberError::Storage(e.to_string()))?;
        let invitation_id = InvitationId::new(&env.ids().next_id().to_string());
        let mut raw_proof = [0u8; 32];
        env.entropy()
            .fill(&mut raw_proof)
            .map_err(|e| MemberError::Storage(e.to_string()))?;
        let proof_token = URL_SAFE_NO_PAD.encode(raw_proof);
        let proof_hash = hex_sha256(&proof_token);

        let now = now_millis(&self.ctx);
        let ttl_ms = i64::try_from(self.config.ttl_seconds)
            .unwrap_or(i64::MAX / 1000)
            .saturating_mul(1000);
        let expires_at = now.saturating_add(ttl_ms);

        self.store
            .execute(
                "INSERT INTO tenant_invitations \
                 (id, tenant_id, recipient_email, target_role, state, proof_token_hash, invited_by, account_id, expires_at, created_at, accepted_at) \
                 VALUES (?, ?, ?, ?, 'pending', ?, ?, NULL, ?, ?, NULL)",
                &[
                    DataValue::Text(invitation_id.as_str().to_string()),
                    DataValue::Text(tenant.as_str().to_string()),
                    DataValue::Text(recipient.as_str().to_string()),
                    DataValue::Text(target_role.as_db_str().to_string()),
                    DataValue::Text(proof_hash),
                    DataValue::Text(actor.as_str().to_string()),
                    DataValue::Integer(expires_at),
                    DataValue::Integer(now),
                ],
            )
            .await
            .map_err(|e| MemberError::Storage(e.to_string()))?;

        let message = EmailMessage::new(
            DeliveryEmailAddress::new(self.config.from_address.clone()),
            [DeliveryEmailAddress::new(recipient.as_str().to_string())],
            format!("Invitation to join {}", tenant.as_str()),
        )
        .with_text(format!(
            "You are invited to tenant {} as {}.\nInvitation ID: {}\nMailbox proof: {}\n",
            tenant.as_str(),
            target_role.as_db_str(),
            invitation_id.as_str(),
            proof_token
        ));

        self.email_sender
            .send(&message, &self.ctx)
            .await
            .map_err(|e| MemberError::Storage(format!("email delivery failed: {e}")))?;

        info!(
            tenant = %tenant.as_str(),
            invitation_id = %invitation_id.as_str(),
            role = ?target_role,
            "created pending invitation and sent email"
        );
        Ok(Invitation {
            id: invitation_id,
            tenant: tenant.clone(),
            recipient,
            role: target_role,
        })
    }

    #[instrument(skip(self), fields(tenant = %tenant.as_str(), actor = %actor.as_str(), member = %member.as_str()))]
    async fn view_linked_methods(
        &self,
        tenant: &TenantId,
        actor: &AccountId,
        member: &AccountId,
    ) -> Result<Vec<LinkedMethod>, MemberError> {
        load_member_linked_methods(self.store.as_ref(), tenant, actor, member).await
    }

    async fn invitations(&self, tenant: &TenantId) -> Result<Vec<Invitation>, MemberError> {
        let mut stream = self
            .store
            .query(
                "SELECT id, tenant_id, recipient_email, target_role \
                 FROM tenant_invitations WHERE tenant_id = ? ORDER BY created_at ASC, id ASC",
                &[DataValue::Text(tenant.as_str().to_string())],
            )
            .await
            .map_err(|e| MemberError::Storage(e.to_string()))?;

        let mut list = Vec::new();
        while let Some(row) = stream.next().await {
            let row = row.map_err(|e| MemberError::Storage(e.to_string()))?;
            let id: String = row
                .get_by_name("id")
                .map_err(|e| MemberError::Storage(e.to_string()))?;
            let tenant_id: String = row
                .get_by_name("tenant_id")
                .map_err(|e| MemberError::Storage(e.to_string()))?;
            let recipient_email: String = row
                .get_by_name("recipient_email")
                .map_err(|e| MemberError::Storage(e.to_string()))?;
            let role_raw: String = row
                .get_by_name("target_role")
                .map_err(|e| MemberError::Storage(e.to_string()))?;
            let role = Role::from_db_str(&role_raw)
                .ok_or_else(|| MemberError::Storage(format!("unknown role: {role_raw}")))?;
            list.push(Invitation {
                id: InvitationId::new(&id),
                tenant: TenantId::new(&tenant_id),
                recipient: EmailAddress::new(&recipient_email),
                role,
            });
        }
        Ok(list)
    }

    async fn has_membership(
        &self,
        tenant: &TenantId,
        account: &AccountId,
        role: Role,
    ) -> Result<bool, MemberError> {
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
            .map_err(|e| MemberError::Storage(e.to_string()))?;

        match stream.next().await {
            Some(Ok(row)) => {
                let role_raw: String = row
                    .get_by_name("role")
                    .map_err(|e| MemberError::Storage(e.to_string()))?;
                let state: String = row
                    .get_by_name("state")
                    .map_err(|e| MemberError::Storage(e.to_string()))?;
                Ok(state == "active" && Role::from_db_str(&role_raw) == Some(role))
            }
            Some(Err(e)) => Err(MemberError::Storage(e.to_string())),
            None => Ok(false),
        }
    }
}
