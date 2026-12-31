//! Platform ownership setup for a single identity provider instance.
//!
//! A deployer supplies a startup-only setup secret and confirms control of the
//! configured owner mailbox. The service records one sole SuperAdmin in primary
//! Structured Query Language (SQL) storage and never stores the startup secret,
//! its hash, or a separate used flag.

use std::sync::Arc;

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine as _;
use derive_more::{Display, Error};
use foundation_context::Ctx;
use foundation_db::{DataValue, QueryStore};
use foundation_email::{EmailAddress, EmailMessage, EmailSender};
use futures_lite::StreamExt;
use serde::{Deserialize, Serialize};
use tracing::{debug, info, instrument, warn};

use crate::server::models::client::hex_sha256;
use crate::shared::clock::now_millis;
use crate::shared::constant_time_eq;

/// Default lifetime of a platform setup mailbox proof token in seconds.
///
/// Matches the 15-minute verification link lifetime common in authentication servers.
pub const DEFAULT_OWNERSHIP_PROOF_TTL_SECONDS: u64 = 900;

/// Default sender address used when no explicit sender address is configured.
pub const DEFAULT_OWNERSHIP_FROM_ADDRESS: &str = "noreply@localhost";

/// Database token type stored in `verification_tokens` for platform setup proofs.
const PLATFORM_SETUP_TOKEN_TYPE: &str = "platform_setup";

/// Main user identifier for a platform person.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct UserId(String);

impl UserId {
    /// Construct a user identifier from text.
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

impl core::fmt::Display for UserId {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(&self.0)
    }
}

/// Mailbox proof token issued during first-time platform setup.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Token(String);

impl Token {
    /// Construct a mailbox proof token from text.
    #[must_use]
    pub fn new(value: &str) -> Self {
        Self(value.to_owned())
    }

    /// Return the token value as a string slice.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Result returned when first-time setup sends a mailbox proof token.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SetupStarted {
    /// Configured owner email address that receives the proof message.
    pub recipient: String,
    /// Proof token sent to the configured owner mailbox.
    pub token: Token,
}

/// Mailbox verification message sent to the configured owner address.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SetupMail {
    /// Configured owner email address.
    pub recipient: String,
    /// Proof token that confirms mailbox control.
    pub token: Token,
}

/// Result returned when first-time setup establishes the sole platform owner.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OwnershipEstablished {
    /// Main user identifier of the sole `SuperAdmin`.
    pub owner: UserId,
}

/// Errors returned during first-time platform ownership setup.
#[derive(Clone, Copy, Debug, Display, Error, PartialEq, Eq)]
pub enum SetupError {
    /// The caller supplied a setup secret that does not match startup input.
    #[display("the setup secret is incorrect")]
    IncorrectSecret,
    /// The caller supplied a missing, expired, consumed, or unknown setup token.
    #[display("the setup token is invalid")]
    TokenInvalid,
    /// First-time setup is closed because a `SuperAdmin` already exists.
    #[display("first-time setup is closed")]
    OwnershipClosed,
    /// Primary storage cannot confirm whether an owner already exists.
    #[display("the ownership state cannot be confirmed")]
    OwnershipUnknown,
}

/// Current first-time setup state derived from primary storage.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SetupState {
    /// Primary storage is available and holds no `SuperAdmin` record.
    Open,
    /// Primary storage holds the sole `SuperAdmin` record.
    Closed,
    /// Primary storage cannot confirm whether an owner record exists.
    Unknown,
}

/// Snapshot of platform ownership and tenant count.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ownership {
    /// Current first-time setup state.
    pub state: SetupState,
    /// Sole `SuperAdmin` user identifier, if established.
    pub owner: Option<UserId>,
    /// Number of provisioned tenants in primary storage.
    pub tenant_count: usize,
}

/// Configuration for [`SqlOwnershipService`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OwnershipConfig {
    /// Lifetime of a setup mailbox proof token in seconds.
    pub proof_ttl_seconds: u64,
    /// Sender address placed on setup verification emails.
    pub from_address: String,
}

impl Default for OwnershipConfig {
    fn default() -> Self {
        Self {
            proof_ttl_seconds: DEFAULT_OWNERSHIP_PROOF_TTL_SECONDS,
            from_address: DEFAULT_OWNERSHIP_FROM_ADDRESS.to_string(),
        }
    }
}

impl OwnershipConfig {
    /// Set the mailbox proof lifetime in seconds.
    #[must_use]
    pub fn with_proof_ttl_seconds(mut self, seconds: u64) -> Self {
        self.proof_ttl_seconds = seconds;
        self
    }

    /// Set the sender email address for setup verification messages.
    #[must_use]
    pub fn with_from_address(mut self, address: impl Into<String>) -> Self {
        self.from_address = address.into();
        self
    }
}

/// Production asynchronous interface for establishing the sole platform owner.
#[async_trait::async_trait]
pub trait OwnershipService: Send + Sync {
    /// Verify the startup secret and send a mailbox proof token to the configured owner address.
    async fn start_setup(&self, actor: UserId, secret: &str) -> Result<SetupStarted, SetupError>;

    /// Verify the mailbox proof token and atomically claim sole platform ownership.
    async fn establish_owner(
        &self,
        actor: UserId,
        token: &Token,
    ) -> Result<OwnershipEstablished, SetupError>;

    /// Read current ownership state and tenant count from primary storage.
    async fn read_ownership(&self) -> Ownership;
}

/// SQL-backed [`OwnershipService`] using `super_admin` and `verification_tokens`.
pub struct SqlOwnershipService<QS: QueryStore + ?Sized + 'static> {
    store: Arc<QS>,
    email_sender: Arc<dyn EmailSender>,
    ctx: Ctx,
    startup_secret: String,
    owner_email: String,
    config: OwnershipConfig,
}

impl<QS: QueryStore + ?Sized + 'static> SqlOwnershipService<QS> {
    /// Create a SQL-backed ownership service with injected startup inputs and effects.
    #[must_use]
    pub fn new(
        store: Arc<QS>,
        email_sender: Arc<dyn EmailSender>,
        ctx: Ctx,
        startup_secret: impl Into<String>,
        owner_email: impl Into<String>,
        config: OwnershipConfig,
    ) -> Self {
        Self {
            store,
            email_sender,
            ctx,
            startup_secret: startup_secret.into(),
            owner_email: owner_email.into().trim().to_ascii_lowercase(),
            config,
        }
    }

    async fn count_tenants(&self) -> Result<usize, SetupError> {
        let mut stream = self
            .store
            .query("SELECT COUNT(*) AS cnt FROM tenants", &[])
            .await
            .map_err(|_| SetupError::OwnershipUnknown)?;

        let Some(row) = stream.next().await else {
            return Ok(0);
        };
        let row = row.map_err(|_| SetupError::OwnershipUnknown)?;
        let count: i64 = row
            .get_by_name("cnt")
            .map_err(|_| SetupError::OwnershipUnknown)?;
        usize::try_from(count).map_err(|_| SetupError::OwnershipUnknown)
    }

    async fn load_owner_id(&self) -> Result<Option<UserId>, SetupError> {
        let mut stream = self
            .store
            .query(
                "SELECT main_user_id FROM super_admin WHERE singleton = 1",
                &[],
            )
            .await
            .map_err(|_| SetupError::OwnershipUnknown)?;

        match stream.next().await {
            Some(Ok(row)) => {
                let id: String = row
                    .get_by_name("main_user_id")
                    .map_err(|_| SetupError::OwnershipUnknown)?;
                Ok(Some(UserId::new(&id)))
            }
            Some(Err(_)) => Err(SetupError::OwnershipUnknown),
            None => Ok(None),
        }
    }
}

#[async_trait::async_trait]
impl<QS: QueryStore + ?Sized + 'static> OwnershipService for SqlOwnershipService<QS> {
    #[instrument(skip(self, secret), fields(actor = %actor.as_str()))]
    async fn start_setup(&self, actor: UserId, secret: &str) -> Result<SetupStarted, SetupError> {
        let ownership = self.read_ownership().await;
        match ownership.state {
            SetupState::Closed => return Err(SetupError::OwnershipClosed),
            SetupState::Unknown => return Err(SetupError::OwnershipUnknown),
            SetupState::Open => {}
        }

        if self.startup_secret.is_empty()
            || !constant_time_eq(self.startup_secret.as_bytes(), secret.as_bytes())
        {
            warn!("rejected platform ownership setup with incorrect secret");
            return Err(SetupError::IncorrectSecret);
        }

        let env = self
            .ctx
            .require_env()
            .map_err(|_| SetupError::OwnershipUnknown)?;
        let mut raw_token = [0u8; 32];
        env.entropy()
            .fill(&mut raw_token)
            .map_err(|_| SetupError::OwnershipUnknown)?;
        let raw_token_str = URL_SAFE_NO_PAD.encode(raw_token);
        let token_hash = hex_sha256(&raw_token_str);
        let token_id = env.ids().next_id().to_string();

        let now = now_millis(&self.ctx);
        let ttl_ms = i64::try_from(self.config.proof_ttl_seconds)
            .unwrap_or(i64::MAX / 1000)
            .saturating_mul(1000);
        let expires_at = now.saturating_add(ttl_ms);

        let metadata = serde_json::json!({
            "recipient": self.owner_email,
        })
        .to_string();

        self.store
            .execute(
                "INSERT INTO verification_tokens (id, identifier, token, type, expires_at, created_at, consumed_at, metadata) \
                 VALUES (?, ?, ?, ?, ?, ?, NULL, ?)",
                &[
                    DataValue::Text(token_id),
                    DataValue::Text(actor.as_str().to_string()),
                    DataValue::Text(token_hash),
                    DataValue::Text(PLATFORM_SETUP_TOKEN_TYPE.to_string()),
                    DataValue::Integer(expires_at),
                    DataValue::Integer(now),
                    DataValue::Text(metadata),
                ],
            )
            .await
            .map_err(|_| SetupError::OwnershipUnknown)?;

        let message = EmailMessage::new(
            EmailAddress::new(self.config.from_address.clone()),
            [EmailAddress::new(self.owner_email.clone())],
            "Confirm platform owner setup",
        )
        .with_text(format!(
            "Platform setup verification token: {raw_token_str}\n"
        ));

        self.email_sender
            .send(&message, &self.ctx)
            .await
            .map_err(|_| SetupError::OwnershipUnknown)?;

        info!("sent platform ownership mailbox verification token");
        Ok(SetupStarted {
            recipient: self.owner_email.clone(),
            token: Token::new(&raw_token_str),
        })
    }

    #[instrument(skip(self, token), fields(actor = %actor.as_str()))]
    async fn establish_owner(
        &self,
        actor: UserId,
        token: &Token,
    ) -> Result<OwnershipEstablished, SetupError> {
        let ownership = self.read_ownership().await;
        match ownership.state {
            SetupState::Closed => return Err(SetupError::OwnershipClosed),
            SetupState::Unknown => return Err(SetupError::OwnershipUnknown),
            SetupState::Open => {}
        }

        let token_hash = hex_sha256(token.as_str());
        let now = now_millis(&self.ctx);

        let mut stream = self
            .store
            .query(
                "SELECT id FROM verification_tokens \
                 WHERE token = ? AND identifier = ? AND type = ? \
                 AND consumed_at IS NULL AND expires_at > ?",
                &[
                    DataValue::Text(token_hash),
                    DataValue::Text(actor.as_str().to_string()),
                    DataValue::Text(PLATFORM_SETUP_TOKEN_TYPE.to_string()),
                    DataValue::Integer(now),
                ],
            )
            .await
            .map_err(|_| SetupError::OwnershipUnknown)?;

        let token_row_id: String = match stream.next().await {
            Some(Ok(row)) => row
                .get_by_name("id")
                .map_err(|_| SetupError::OwnershipUnknown)?,
            Some(Err(_)) => return Err(SetupError::OwnershipUnknown),
            None => {
                debug!("platform setup token not found, expired, or mismatched");
                return Err(SetupError::TokenInvalid);
            }
        };
        drop(stream);

        let consumed = self
            .store
            .execute(
                "UPDATE verification_tokens SET consumed_at = ? WHERE id = ? AND consumed_at IS NULL",
                &[DataValue::Integer(now), DataValue::Text(token_row_id)],
            )
            .await
            .map_err(|_| SetupError::OwnershipUnknown)?;

        if consumed != 1 {
            return Err(SetupError::TokenInvalid);
        }

        let claimed = self
            .store
            .execute(
                "INSERT INTO super_admin (singleton, main_user_id, email, established_at) \
                 VALUES (1, ?, ?, ?) ON CONFLICT(singleton) DO NOTHING",
                &[
                    DataValue::Text(actor.as_str().to_string()),
                    DataValue::Text(self.owner_email.clone()),
                    DataValue::Integer(now),
                ],
            )
            .await
            .map_err(|_| SetupError::OwnershipUnknown)?;

        if claimed != 1 {
            warn!("concurrent platform ownership claim lost singleton race");
            return Err(SetupError::OwnershipClosed);
        }

        info!(owner = %actor.as_str(), "established sole platform SuperAdmin");
        Ok(OwnershipEstablished { owner: actor })
    }

    #[instrument(skip(self))]
    async fn read_ownership(&self) -> Ownership {
        let Ok(owner) = self.load_owner_id().await else {
            warn!("cannot confirm platform ownership state from storage");
            return Ownership {
                state: SetupState::Unknown,
                owner: None,
                tenant_count: 0,
            };
        };

        let Ok(tenant_count) = self.count_tenants().await else {
            warn!("cannot read tenant count from storage");
            return Ownership {
                state: SetupState::Unknown,
                owner: None,
                tenant_count: 0,
            };
        };

        let state = if owner.is_some() {
            SetupState::Closed
        } else {
            SetupState::Open
        };

        Ownership {
            state,
            owner,
            tenant_count,
        }
    }
}
