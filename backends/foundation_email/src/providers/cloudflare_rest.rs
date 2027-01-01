//! Cloudflare Email Sending Representational State Transfer (REST) provider.

use std::collections::BTreeMap;

use foundation_context::Ctx;
use foundation_netio::shared::http::SimpleHeader;
use foundation_netio::DynNetClient;
use serde::{Deserialize, Serialize};
use tracing::info;
use zeroize::Zeroizing;

use super::http::{post_json, validate_http_base_url};
use crate::error::EmailError;
use crate::sender::EmailSender;
use crate::types::{
    accepted_at_ms, contains_header_control, next_message_id, EmailAddress, EmailLimits,
    EmailMessage, EmailReceipt,
};

/// Default base URL for the Cloudflare REST API.
pub const DEFAULT_CLOUDFLARE_BASE_URL: &str = "https://api.cloudflare.com";

/// Sends emails through the Cloudflare Email Sending REST API.
#[derive(Clone)]
pub struct CloudflareRestEmailSender {
    base_url: String,
    account_id: String,
    api_token: Zeroizing<String>,
    http: DynNetClient,
    limits: EmailLimits,
}

impl std::fmt::Debug for CloudflareRestEmailSender {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CloudflareRestEmailSender")
            .field("base_url", &self.base_url)
            .field("account_id", &self.account_id)
            .field("api_token", &"<redacted>")
            .field("limits", &self.limits)
            .finish_non_exhaustive()
    }
}

impl CloudflareRestEmailSender {
    /// Creates a Cloudflare Email Sending REST client targeting the default API origin.
    ///
    /// # Errors
    ///
    /// Returns [`EmailError::InvalidConfig`] when `account_id` or `api_token`
    /// is empty or contains invalid characters.
    pub fn new(
        account_id: impl Into<String>,
        api_token: impl Into<String>,
        http: DynNetClient,
    ) -> Result<Self, EmailError> {
        let account_id = account_id.into();
        if contains_header_control(&account_id) {
            return Err(EmailError::InvalidConfig(
                "Cloudflare account_id contains control characters".to_string(),
            ));
        }
        let trimmed_account = account_id.trim();
        if trimmed_account.is_empty()
            || trimmed_account.contains('/')
            || trimmed_account.contains('?')
            || trimmed_account.contains('#')
        {
            return Err(EmailError::InvalidConfig(
                "Cloudflare account_id is empty or contains invalid characters".to_string(),
            ));
        }

        let api_token = api_token.into();
        if contains_header_control(&api_token) {
            return Err(EmailError::InvalidConfig(
                "Cloudflare api_token contains control characters".to_string(),
            ));
        }
        let trimmed_token = api_token.trim();
        if trimmed_token.is_empty() {
            return Err(EmailError::InvalidConfig(
                "Cloudflare api_token is empty".to_string(),
            ));
        }

        Ok(Self {
            base_url: DEFAULT_CLOUDFLARE_BASE_URL.to_string(),
            account_id: trimmed_account.to_string(),
            api_token: Zeroizing::new(trimmed_token.to_string()),
            http,
            limits: EmailLimits::default(),
        })
    }

    /// Overrides the Cloudflare REST API base URL.
    ///
    /// # Errors
    ///
    /// Returns [`EmailError::InvalidConfig`] when `base_url` is not a valid
    /// Hypertext Transfer Protocol (HTTP) or HTTPS URL.
    pub fn with_base_url(mut self, base_url: impl Into<String>) -> Result<Self, EmailError> {
        self.base_url = validate_http_base_url(&base_url.into(), "Cloudflare base_url")?;
        Ok(self)
    }

    /// Replaces the validation and error-body limits.
    #[must_use]
    pub fn with_limits(mut self, limits: EmailLimits) -> Self {
        self.limits = limits;
        self
    }

    fn endpoint_url(&self) -> String {
        format!(
            "{}/client/v4/accounts/{}/email/sending/send",
            self.base_url, self.account_id
        )
    }
}

#[derive(Serialize)]
struct CfAddress<'a> {
    address: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<&'a str>,
}

impl<'a> From<&'a EmailAddress> for CfAddress<'a> {
    fn from(value: &'a EmailAddress) -> Self {
        Self {
            address: &value.email,
            name: value
                .name
                .as_deref()
                .map(str::trim)
                .filter(|name| !name.is_empty()),
        }
    }
}

#[derive(Serialize)]
struct CfEmailPayload<'a> {
    from: CfAddress<'a>,
    to: Vec<CfAddress<'a>>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    cc: Vec<CfAddress<'a>>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    bcc: Vec<CfAddress<'a>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    reply_to: Option<CfAddress<'a>>,
    subject: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    text: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    html: Option<&'a str>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    headers: &'a BTreeMap<String, String>,
}

#[derive(Deserialize)]
struct CfSendResponse {
    #[serde(default)]
    success: Option<bool>,
    #[serde(default)]
    message_id: Option<String>,
    #[serde(default)]
    id: Option<String>,
    #[serde(default)]
    result: Option<CfSendResult>,
}

#[derive(Deserialize)]
struct CfSendResult {
    #[serde(default)]
    message_id: Option<String>,
    #[serde(default)]
    id: Option<String>,
    #[serde(default)]
    delivered: Vec<String>,
    #[serde(default)]
    queued: Vec<String>,
    #[serde(default)]
    permanent_bounces: Vec<String>,
}

fn non_empty(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(ToOwned::to_owned)
}

#[async_trait::async_trait]
impl EmailSender for CloudflareRestEmailSender {
    #[tracing::instrument(skip_all, fields(provider = "cloudflare_rest", recipient_count = message.to.len()))]
    async fn send(&self, message: &EmailMessage, ctx: &Ctx) -> Result<EmailReceipt, EmailError> {
        message.validate(&self.limits)?;

        let payload = CfEmailPayload {
            from: CfAddress::from(&message.from),
            to: message.to.iter().map(CfAddress::from).collect(),
            cc: message.cc.iter().map(CfAddress::from).collect(),
            bcc: message.bcc.iter().map(CfAddress::from).collect(),
            reply_to: message.reply_to.as_ref().map(CfAddress::from),
            subject: &message.subject,
            text: message.text.as_deref(),
            html: message.html.as_deref(),
            headers: &message.headers,
        };
        let body = serde_json::to_string(&payload).map_err(|err| {
            EmailError::InvalidMessage(format!("failed to serialize Cloudflare email body: {err}"))
        })?;

        let mut headers = vec![
            (SimpleHeader::CONTENT_TYPE, "application/json".to_string()),
            (
                SimpleHeader::AUTHORIZATION,
                format!("Bearer {}", self.api_token.as_str()),
            ),
        ];
        if let Some(key) = &message.idempotency_key {
            headers.push((SimpleHeader::custom("Idempotency-Key"), key.clone()));
        }

        let (status, response_text) = post_json(
            &self.http,
            &self.endpoint_url(),
            &headers,
            body,
            self.limits.max_error_body_bytes,
            "cloudflare_rest",
        )
        .await?;

        let parsed: CfSendResponse = serde_json::from_str(&response_text).map_err(|err| {
            EmailError::Transport(format!("failed to parse Cloudflare response JSON: {err}"))
        })?;
        if parsed.success == Some(false) {
            return Err(EmailError::ProviderRejected {
                status,
                body: response_text,
            });
        }
        if let Some(result) = &parsed.result {
            if result.delivered.is_empty()
                && result.queued.is_empty()
                && !result.permanent_bounces.is_empty()
            {
                return Err(EmailError::ProviderRejected {
                    status,
                    body: response_text,
                });
            }
        }

        let message_id = parsed
            .result
            .as_ref()
            .and_then(|res| {
                non_empty(res.message_id.as_deref()).or_else(|| non_empty(res.id.as_deref()))
            })
            .or_else(|| non_empty(parsed.message_id.as_deref()))
            .or_else(|| non_empty(parsed.id.as_deref()))
            .map_or_else(|| next_message_id(ctx), Ok)?;

        let receipt = EmailReceipt {
            message_id,
            provider: "cloudflare_rest".to_string(),
            accepted_at_ms: accepted_at_ms(ctx)?,
        };
        info!(
            provider = "cloudflare_rest",
            message_id = %receipt.message_id,
            "email accepted by Cloudflare REST API"
        );
        Ok(receipt)
    }
}
