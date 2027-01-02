//! Headless platform owner setup email, resend, completion, and pre-setup
//! Application Programming Interface (API) lockdown helpers.
//!
//! This module contains only headless JavaScript Object Notation (JSON) and
//! domain logic. Hypertext Markup Language (HTML) templates and browser page
//! redirects stay in the hosting web application or Worker.

use std::sync::Arc;

use foundation_context::Ctx;
use foundation_db::{DataValue, KeyValueStore, QueryStore};
use foundation_email::{EmailAddress, EmailMessage, EmailSender};
use futures_lite::StreamExt;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use tracing::{info, instrument, warn};

use crate::server::config::IdpConfig;
use crate::server::handlers::{HandlerResponse, IdpError};
use crate::server::models::User;
use crate::server::services::{AuditOutcome, AuditRecord, AuditSink, SessionService};
use crate::server::storage::{self, HandlerStorage};
use crate::shared::credential_store::KvCredentialStore;

/// Key-value store marker key that records initial setup email delivery.
pub const SETUP_EMAIL_SENT_KEY: &str = "platform:setup_email_sent";

/// Safe error message returned when `PLATFORM_SETUP_SECRET` is absent.
pub const MISSING_SETUP_SECRET_MSG: &str =
    "PLATFORM_SETUP_SECRET is not configured. Inject it via foundation-secrets or wrangler secret put.";

/// Safe error message returned when `PLATFORM_OWNER_EMAIL` is absent.
pub const MISSING_OWNER_EMAIL_MSG: &str =
    "PLATFORM_OWNER_EMAIL is not configured. Inject it via foundation-secrets or wrangler secret put.";

/// Request body for `POST /auth/v1/platform/ownership/complete` and direct
/// secret-mode `POST /auth/v1/platform/ownership/claim`.
#[derive(Debug, Clone, Deserialize)]
pub struct DirectOwnershipSetupRequest {
    /// Bootstrap setup secret entered by the platform owner.
    pub secret: String,
    /// Optional owner email address checked against the configured owner email.
    #[serde(default)]
    pub email: Option<String>,
}

fn now_millis(ctx: &Ctx) -> i64 {
    ctx.clock()
        .wall_now()
        .duration_since(foundation_context::SystemTime::UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX))
}

fn normalized_owner_email(config: &IdpConfig) -> Option<String> {
    config
        .platform_owner_email
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_ascii_lowercase)
}

fn escape_html_attr(raw: &str) -> String {
    raw.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Compare two secret strings in fixed time using Secure Hash Algorithm 256
/// (SHA-256) digests.
#[must_use]
pub fn constant_time_secret_eq(expected: &str, provided: &str) -> bool {
    if expected.is_empty() || provided.is_empty() {
        return false;
    }
    let expected_hash = Sha256::digest(expected.as_bytes());
    let provided_hash = Sha256::digest(provided.as_bytes());
    let mut diff = 0u8;
    for (a, b) in expected_hash.iter().zip(provided_hash.iter()) {
        diff |= a ^ b;
    }
    diff == 0
}

/// Build the platform setup Uniform Resource Locator (URL) with the
/// URL-encoded owner email and zero secret value.
#[must_use]
pub fn build_setup_link(issuer_url: &str, owner_email: &str) -> String {
    let encoded_email = urlencoding::encode(owner_email);
    format!(
        "{}/setup?email={encoded_email}",
        issuer_url.trim_end_matches('/')
    )
}

/// Return `true` when `path` belongs to the platform ownership setup route
/// family.
#[must_use]
pub fn is_ownership_path(path: &str) -> bool {
    path == "/auth/v1/platform/ownership" || path.starts_with("/auth/v1/platform/ownership/")
}

/// Build the standard HTTP 403 JSON response for pre-setup API lockdown.
#[must_use]
pub fn pre_setup_api_lockdown_response() -> HandlerResponse {
    HandlerResponse {
        status: 403,
        body: serde_json::json!({
            "error": "platform_setup_required",
            "error_description": "Platform owner setup must be completed before accessing this endpoint.",
        }),
        headers: vec![],
    }
}

/// Return `true` when a `SuperAdmin` owner row exists in `super_admin`.
///
/// # Errors
///
/// Returns [`IdpError::ServiceUnavailable`] when the ownership table cannot be
/// queried.
#[instrument(skip_all)]
pub async fn platform_has_owner(query_store: &dyn QueryStore) -> Result<bool, IdpError> {
    let mut stream = query_store
        .query("SELECT COUNT(*) AS cnt FROM super_admin", &[])
        .await
        .map_err(|e| {
            IdpError::ServiceUnavailable(format!("Cannot confirm platform ownership state: {e}"))
        })?;
    match stream.next().await {
        Some(Ok(row)) => {
            let count: i64 = row.get_by_name("cnt").map_err(|e| {
                IdpError::ServiceUnavailable(format!("Cannot confirm platform ownership state: {e}"))
            })?;
            Ok(count > 0)
        }
        Some(Err(e)) => Err(IdpError::ServiceUnavailable(format!(
            "Cannot confirm platform ownership state: {e}"
        ))),
        None => Ok(false),
    }
}

/// Send the platform owner setup link email without any secret value.
///
/// # Errors
///
/// Returns [`IdpError::ServiceUnavailable`] when email delivery fails.
#[instrument(skip_all, fields(recipient = %owner_email))]
pub async fn send_platform_setup_email(
    config: &IdpConfig,
    email_sender: &dyn EmailSender,
    owner_email: &str,
    ctx: &Ctx,
) -> Result<(), IdpError> {
    let setup_url = build_setup_link(&config.issuer_url, owner_email);
    let safe_email = escape_html_attr(owner_email);
    let safe_url = escape_html_attr(&setup_url);

    let text_body = format!(
        "Your platform is ready for initial owner setup.\n\n\
         Accepted owner email: {owner_email}\n\n\
         Open this link and enter your setup secret to establish sole SuperAdmin ownership:\n\
         {setup_url}\n\n\
         For security, this email does not include your setup secret.\n"
    );
    let html_body = format!(
        "<p>Your platform is ready for initial owner setup.</p>\
         <p><strong>Accepted owner email:</strong> {safe_email}</p>\
         <p>Open the link below and enter your setup secret to establish sole SuperAdmin ownership:</p>\
         <p><a href=\"{safe_url}\">{safe_url}</a></p>\
         <p>For security, this email does not include your setup secret.</p>"
    );

    let message = EmailMessage::new(
        EmailAddress::new(config.effective_email_from()),
        [EmailAddress::new(owner_email.to_string())],
        "Complete Platform Owner Setup",
    )
    .with_text(text_body)
    .with_html(html_body);

    email_sender
        .send(&message, ctx)
        .await
        .map_err(|err| IdpError::ServiceUnavailable(format!("Could not send setup email: {err}")))?;
    info!(recipient = %owner_email, "sent platform owner setup email");
    Ok(())
}

/// Send the initial platform setup email once on a fresh deployment.
///
/// Uses `kv_store` key [`SETUP_EMAIL_SENT_KEY`] with atomic insert-if-absent
/// semantics so only the first caller dispatches the email. Returns `true` when
/// this call sent the email and `false` when it was already sent or skipped.
#[instrument(skip_all)]
pub async fn ensure_initial_setup_email_sent<KV: KeyValueStore + Clone>(
    config: &IdpConfig,
    kv_store: &KV,
    email_sender: &dyn EmailSender,
    ctx: &Ctx,
) -> bool {
    let Some(owner_email) = normalized_owner_email(config) else {
        return false;
    };
    let marker = serde_json::json!({
        "recipient": owner_email,
        "sent_at": now_millis(ctx),
    });
    match kv_store
        .insert_if_absent_async(SETUP_EMAIL_SENT_KEY, marker)
        .await
    {
        Ok(true) => {
            if let Err(err) =
                send_platform_setup_email(config, email_sender, &owner_email, ctx).await
            {
                warn!(error = %err, "initial platform setup email send failed");
                let _ = kv_store.delete(SETUP_EMAIL_SENT_KEY).await;
                return false;
            }
            true
        }
        Ok(false) => false,
        Err(err) => {
            warn!(error = %err, "failed to check initial setup email marker");
            false
        }
    }
}

/// Resend the platform setup email before ownership is established.
///
/// Returns HTTP 202 before setup and HTTP 409 after setup.
///
/// # Errors
///
/// Returns [`IdpError::Conflict`] when ownership is already established, or
/// [`IdpError::ServiceUnavailable`] when owner email or email delivery is not
/// configured.
#[instrument(skip_all)]
pub async fn resend_setup_email<KV: KeyValueStore + Clone>(
    config: &IdpConfig,
    storage: &HandlerStorage<KV>,
    email_sender: Option<&Arc<dyn EmailSender>>,
    ctx: &Ctx,
) -> Result<HandlerResponse, IdpError> {
    if platform_has_owner(storage.query_store.as_ref()).await? {
        return Err(IdpError::Conflict(
            "Platform ownership is already established.".into(),
        ));
    }

    let owner_email = normalized_owner_email(config)
        .ok_or_else(|| IdpError::ServiceUnavailable(MISSING_OWNER_EMAIL_MSG.into()))?;
    let sender = email_sender
        .cloned()
        .ok_or_else(|| IdpError::ServiceUnavailable("Email sender is not configured".into()))?;

    send_platform_setup_email(config, sender.as_ref(), &owner_email, ctx).await?;

    let marker = serde_json::json!({
        "recipient": owner_email,
        "sent_at": now_millis(ctx),
    });
    let _ = storage
        .cache
        .insert_if_absent_async(SETUP_EMAIL_SENT_KEY, marker)
        .await;

    Ok(HandlerResponse::accepted(serde_json::json!({
        "status": "setup_email_sent",
        "recipient": owner_email,
    })))
}

fn new_verified_owner_user(ctx: &Ctx, email: &str, now: i64) -> Result<User, IdpError> {
    let env = ctx
        .require_env()
        .map_err(|e| IdpError::Internal(format!("Missing host context: {e}")))?;
    let id = env
        .entropy()
        .uuid_v4()
        .map_err(|e| IdpError::Internal(format!("UUID generation failed: {e}")))?
        .to_string();
    Ok(User {
        id,
        email: email.to_string(),
        username: None,
        password_hash: None,
        email_verified: true,
        email_verified_at: Some(now),
        created_at: now,
        updated_at: now,
        metadata: None,
        failed_login_attempts: 0,
        locked_until: None,
        deleted_at: None,
    })
}

async fn find_or_create_owner_user(
    query_store: &dyn QueryStore,
    owner_email: &str,
    now: i64,
    ctx: &Ctx,
) -> Result<String, IdpError> {
    if let Some(existing) = storage::find_user_by_email(query_store, owner_email).await? {
        return Ok(existing.id);
    }
    let user = new_verified_owner_user(ctx, owner_email, now)?;
    storage::create_user(query_store, &user, ctx).await?;
    Ok(user.id)
}

async fn insert_super_admin_audited(
    query_store: &dyn QueryStore,
    audit_sink: &dyn AuditSink,
    owner_user_id: &str,
    owner_email: &str,
    now: i64,
    ctx: &Ctx,
) -> Result<(), IdpError> {
    let audit_id = ctx
        .require_env()
        .map_err(|e| IdpError::Internal(format!("Missing host context: {e}")))?
        .ids()
        .next_id()
        .to_string();

    let audit_record = AuditRecord {
        id: audit_id.clone(),
        actor_id: Some(owner_user_id.to_string()),
        action: "platform.ownership_claim".to_string(),
        resource_type: "platform".to_string(),
        resource_id: Some("singleton".to_string()),
        ip_address: None,
        user_agent: None,
        metadata: serde_json::json!({
            "email": owner_email,
            "mode": "direct_secret",
        }),
        created_at: now,
        outcome: AuditOutcome::Pending,
        detail: None,
    };

    audit_sink
        .record_pending(&audit_record)
        .await
        .map_err(|err| IdpError::AuditUnavailable(format!("Audit log unavailable: {err}")))?;

    let claimed = match query_store
        .execute(
            "INSERT INTO super_admin (singleton, main_user_id, email, established_at) \
             VALUES (1, ?, ?, ?) ON CONFLICT(singleton) DO NOTHING",
            &[
                DataValue::Text(owner_user_id.to_string()),
                DataValue::Text(owner_email.to_string()),
                DataValue::Integer(now),
            ],
        )
        .await
    {
        Ok(rows) => rows,
        Err(err) => {
            let _ = audit_sink.mark_failed(&audit_id, &err.to_string()).await;
            return Err(IdpError::Internal(format!(
                "Failed to establish SuperAdmin: {err}"
            )));
        }
    };

    if claimed != 1 {
        let _ = audit_sink
            .mark_failed(&audit_id, "ownership already closed")
            .await;
        return Err(IdpError::Conflict(
            "Platform ownership is already established.".into(),
        ));
    }

    let _ = audit_sink.mark_succeeded(&audit_id, None).await;
    Ok(())
}

/// Complete platform owner setup using the configured setup secret, establish
/// the sole `SuperAdmin`, record an audit event, and create an authenticated
/// session.
///
/// # Errors
///
/// Returns [`IdpError::Conflict`] if ownership is already established,
/// [`IdpError::ServiceUnavailable`] if setup secret or owner email is missing,
/// [`IdpError::BadRequest`] if the supplied secret is empty,
/// [`IdpError::Forbidden`] if the secret or email does not match, or
/// [`IdpError::AuditUnavailable`] if audit recording fails.
#[instrument(skip_all)]
pub async fn complete_platform_ownership<KV: KeyValueStore + Clone>(
    config: &IdpConfig,
    storage: &HandlerStorage<KV>,
    session_service: &SessionService<KvCredentialStore<KV>>,
    audit_sink: &dyn AuditSink,
    ctx: &Ctx,
    payload: DirectOwnershipSetupRequest,
) -> Result<HandlerResponse, IdpError> {
    if platform_has_owner(storage.query_store.as_ref()).await? {
        return Err(IdpError::Conflict(
            "Platform ownership is already established.".into(),
        ));
    }

    let configured_secret = config
        .platform_setup_secret
        .as_deref()
        .filter(|s| !s.is_empty())
        .ok_or_else(|| IdpError::ServiceUnavailable(MISSING_SETUP_SECRET_MSG.into()))?;
    let owner_email = normalized_owner_email(config)
        .ok_or_else(|| IdpError::ServiceUnavailable(MISSING_OWNER_EMAIL_MSG.into()))?;

    if payload.secret.is_empty() {
        return Err(IdpError::BadRequest("Enter your setup secret.".into()));
    }

    if let Some(provided_email) = payload
        .email
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        if !provided_email.eq_ignore_ascii_case(&owner_email) {
            return Err(IdpError::Forbidden(
                "Email does not match the configured platform owner email.".into(),
            ));
        }
    }

    if !constant_time_secret_eq(configured_secret, &payload.secret) {
        return Err(IdpError::Forbidden(
            "Setup secret is incorrect. Platform setup remains open.".into(),
        ));
    }

    let now = now_millis(ctx);
    let owner_user_id =
        find_or_create_owner_user(storage.query_store.as_ref(), &owner_email, now, ctx).await?;

    insert_super_admin_audited(
        storage.query_store.as_ref(),
        audit_sink,
        &owner_user_id,
        &owner_email,
        now,
        ctx,
    )
    .await?;

    let (_session, cookies) = session_service
        .create_session(&owner_user_id, None, None)
        .await
        .map_err(|e| IdpError::Internal(format!("Session creation failed: {e}")))?;

    let headers: Vec<(String, String)> = cookies
        .iter()
        .map(|cookie| ("Set-Cookie".to_string(), cookie.to_set_cookie_string()))
        .collect();

    info!(owner = %owner_user_id, "established sole SuperAdmin platform ownership");

    Ok(HandlerResponse {
        status: 200,
        body: serde_json::json!({
            "status": "established",
            "owner": owner_user_id,
            "email": owner_email,
            "authenticated": true,
        }),
        headers,
    })
}
