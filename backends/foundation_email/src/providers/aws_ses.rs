//! Amazon Web Services (AWS) Simple Email Service (SES) version 2 provider.
//!
//! This module signs requests with pure-Rust Signature Version 4 (`SigV4`)
//! through `foundation_infracore`, so it runs on both native and WebAssembly
//! (Wasm) targets.

use foundation_context::Ctx;
use foundation_infracore::signer::{self, Credentials, SigV4};
use foundation_netio::shared::http::SimpleHeader;
use foundation_netio::DynNetClient;
use serde::{Deserialize, Serialize};
use sha2::{Digest as _, Sha256};
use tracing::info;
use zeroize::Zeroizing;

use super::http::{post_json, validate_http_origin};
use crate::error::EmailError;
use crate::sender::EmailSender;
use crate::types::{
    accepted_at_ms, contains_header_control, EmailLimits, EmailMessage, EmailReceipt,
};

const SES_SEND_PATH: &str = "/v2/email/outbound-emails";

/// Credentials used to sign AWS SES version 2 requests.
#[derive(Clone)]
pub struct AwsCredentials {
    access_key_id: Zeroizing<String>,
    secret_access_key: Zeroizing<String>,
    session_token: Option<Zeroizing<String>>,
}

impl std::fmt::Debug for AwsCredentials {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AwsCredentials")
            .field("access_key_id", &"<redacted>")
            .field("secret_access_key", &"<redacted>")
            .field(
                "session_token",
                &self.session_token.as_ref().map(|_| "<redacted>"),
            )
            .finish()
    }
}

impl AwsCredentials {
    /// Creates AWS credentials from an access key identifier and secret key.
    ///
    /// # Errors
    ///
    /// Returns [`EmailError::InvalidConfig`] when either value is empty or
    /// contains control characters.
    pub fn new(
        access_key_id: impl Into<String>,
        secret_access_key: impl Into<String>,
    ) -> Result<Self, EmailError> {
        let access_key_id = validate_secret_field(&access_key_id.into(), "AWS access_key_id")?;
        let secret_access_key =
            validate_secret_field(&secret_access_key.into(), "AWS secret_access_key")?;
        Ok(Self {
            access_key_id: Zeroizing::new(access_key_id),
            secret_access_key: Zeroizing::new(secret_access_key),
            session_token: None,
        })
    }

    /// Attaches a temporary AWS session token.
    ///
    /// # Errors
    ///
    /// Returns [`EmailError::InvalidConfig`] when `session_token` is empty or
    /// contains control characters.
    pub fn with_session_token(
        mut self,
        session_token: impl Into<String>,
    ) -> Result<Self, EmailError> {
        let token = validate_secret_field(&session_token.into(), "AWS session_token")?;
        self.session_token = Some(Zeroizing::new(token));
        Ok(self)
    }
}

/// Sends emails through the AWS SES version 2 REST API using `SigV4`.
#[derive(Clone)]
pub struct AwsSesEmailSender {
    region: String,
    endpoint: String,
    canonical_host: String,
    credentials: AwsCredentials,
    http: DynNetClient,
    limits: EmailLimits,
}

impl std::fmt::Debug for AwsSesEmailSender {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AwsSesEmailSender")
            .field("region", &self.region)
            .field("endpoint", &self.endpoint)
            .field("credentials", &self.credentials)
            .field("limits", &self.limits)
            .finish_non_exhaustive()
    }
}

impl AwsSesEmailSender {
    /// Creates an AWS SES version 2 sender targeting the regional AWS endpoint.
    ///
    /// # Errors
    ///
    /// Returns [`EmailError::InvalidConfig`] when `region` is invalid.
    pub fn new(
        region: impl Into<String>,
        credentials: AwsCredentials,
        http: DynNetClient,
    ) -> Result<Self, EmailError> {
        let region = region.into();
        if contains_header_control(&region) {
            return Err(EmailError::InvalidConfig(
                "AWS region contains control characters".to_string(),
            ));
        }
        let trimmed_region = region.trim();
        if trimmed_region.is_empty()
            || trimmed_region.chars().any(char::is_whitespace)
            || trimmed_region.contains('/')
        {
            return Err(EmailError::InvalidConfig(
                "AWS region is empty or contains invalid characters".to_string(),
            ));
        }
        let default_endpoint = format!("https://email.{trimmed_region}.amazonaws.com");
        let (endpoint, canonical_host) =
            validate_http_origin(&default_endpoint, "AWS SES endpoint")?;

        Ok(Self {
            region: trimmed_region.to_string(),
            endpoint,
            canonical_host,
            credentials,
            http,
            limits: EmailLimits::default(),
        })
    }

    /// Overrides the SES origin endpoint, for example for a local test server.
    ///
    /// # Errors
    ///
    /// Returns [`EmailError::InvalidConfig`] when `endpoint` is not a valid
    /// Hypertext Transfer Protocol (HTTP) or HTTPS origin without a path.
    pub fn with_endpoint(mut self, endpoint: impl Into<String>) -> Result<Self, EmailError> {
        let (origin, canonical_host) = validate_http_origin(&endpoint.into(), "AWS SES endpoint")?;
        self.endpoint = origin;
        self.canonical_host = canonical_host;
        Ok(self)
    }

    /// Replaces the validation and error-body limits.
    #[must_use]
    pub fn with_limits(mut self, limits: EmailLimits) -> Self {
        self.limits = limits;
        self
    }

    fn endpoint_url(&self) -> String {
        format!("{}{SES_SEND_PATH}", self.endpoint)
    }
}

#[derive(Serialize)]
#[serde(rename_all = "PascalCase")]
struct SesSendEmailRequest<'a> {
    from_email_address: String,
    destination: SesDestination<'a>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    reply_to_addresses: Vec<&'a str>,
    content: SesContent<'a>,
}

#[derive(Serialize)]
struct SesDestination<'a> {
    #[serde(rename = "ToAddresses")]
    to: Vec<&'a str>,
    #[serde(rename = "CcAddresses", skip_serializing_if = "Vec::is_empty")]
    cc: Vec<&'a str>,
    #[serde(rename = "BccAddresses", skip_serializing_if = "Vec::is_empty")]
    bcc: Vec<&'a str>,
}

#[derive(Serialize)]
#[serde(rename_all = "PascalCase")]
struct SesContent<'a> {
    simple: SesSimpleMessage<'a>,
}

#[derive(Serialize)]
#[serde(rename_all = "PascalCase")]
struct SesSimpleMessage<'a> {
    subject: SesContentPart<'a>,
    body: SesBody<'a>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    headers: Vec<SesMessageHeader<'a>>,
}

#[derive(Serialize)]
#[serde(rename_all = "PascalCase")]
struct SesBody<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    text: Option<SesContentPart<'a>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    html: Option<SesContentPart<'a>>,
}

#[derive(Serialize)]
#[serde(rename_all = "PascalCase")]
struct SesContentPart<'a> {
    data: &'a str,
    charset: &'static str,
}

#[derive(Serialize)]
#[serde(rename_all = "PascalCase")]
struct SesMessageHeader<'a> {
    name: &'a str,
    value: &'a str,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct SesSendEmailResponse {
    message_id: String,
}

fn validate_secret_field(value: &str, label: &str) -> Result<String, EmailError> {
    if contains_header_control(value) {
        return Err(EmailError::InvalidConfig(format!(
            "{label} contains control characters"
        )));
    }
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(EmailError::InvalidConfig(format!("{label} is empty")));
    }
    Ok(trimmed.to_string())
}

#[async_trait::async_trait]
impl EmailSender for AwsSesEmailSender {
    #[tracing::instrument(skip_all, fields(provider = "aws_ses", recipient_count = message.to.len()))]
    async fn send(&self, message: &EmailMessage, ctx: &Ctx) -> Result<EmailReceipt, EmailError> {
        message.validate(&self.limits)?;

        let payload = SesSendEmailRequest {
            from_email_address: message.from.format_rfc5322(),
            destination: SesDestination {
                to: message.to.iter().map(|addr| addr.email.as_str()).collect(),
                cc: message.cc.iter().map(|addr| addr.email.as_str()).collect(),
                bcc: message.bcc.iter().map(|addr| addr.email.as_str()).collect(),
            },
            reply_to_addresses: message
                .reply_to
                .as_ref()
                .map_or_default(|addr| vec![addr.email.as_str()]),
            content: SesContent {
                simple: SesSimpleMessage {
                    subject: SesContentPart {
                        data: &message.subject,
                        charset: "UTF-8",
                    },
                    body: SesBody {
                        text: message.text.as_deref().map(|data| SesContentPart {
                            data,
                            charset: "UTF-8",
                        }),
                        html: message.html.as_deref().map(|data| SesContentPart {
                            data,
                            charset: "UTF-8",
                        }),
                    },
                    headers: message
                        .headers
                        .iter()
                        .map(|(name, value)| SesMessageHeader { name, value })
                        .collect(),
                },
            },
        };
        let body = serde_json::to_string(&payload).map_err(|err| {
            EmailError::InvalidMessage(format!("failed to serialize AWS SES email body: {err}"))
        })?;

        let millis = accepted_at_ms(ctx)?;
        let timestamp = chrono::DateTime::from_timestamp_millis(millis).ok_or_else(|| {
            EmailError::Signing("context clock timestamp is out of range".to_string())
        })?;
        let payload_hash = hex::encode(Sha256::digest(body.as_bytes()));
        let content_type = "application/json";

        let signed = signer::sign(
            &SigV4 {
                service: "ses",
                region: &self.region,
                host: &self.canonical_host,
                method: "POST",
                path: SES_SEND_PATH,
                query: "",
                headers: &[
                    ("content-type", content_type),
                    ("x-amz-content-sha256", &payload_hash),
                ],
                body: body.as_bytes(),
                timestamp,
            },
            &Credentials {
                access_key: &self.credentials.access_key_id,
                secret_key: &self.credentials.secret_access_key,
                session_token: self
                    .credentials
                    .session_token
                    .as_deref()
                    .map(String::as_str),
            },
        )
        .map_err(|err| EmailError::Signing(format!("failed to sign AWS SES request: {err}")))?;

        let mut headers = vec![
            (SimpleHeader::CONTENT_TYPE, content_type.to_string()),
            (SimpleHeader::custom("X-Amz-Date"), signed.amz_date),
            (SimpleHeader::custom("X-Amz-Content-Sha256"), payload_hash),
            (SimpleHeader::AUTHORIZATION, signed.authorization),
        ];
        if let Some(token) = &self.credentials.session_token {
            headers.push((
                SimpleHeader::custom("X-Amz-Security-Token"),
                token.as_str().to_string(),
            ));
        }

        let (_, response_text) = post_json(
            &self.http,
            &self.endpoint_url(),
            &headers,
            body,
            self.limits.max_error_body_bytes,
            "aws_ses",
        )
        .await?;

        let parsed: SesSendEmailResponse = serde_json::from_str(&response_text).map_err(|err| {
            EmailError::Transport(format!("failed to parse AWS SES response JSON: {err}"))
        })?;
        let message_id = parsed.message_id.trim();
        if message_id.is_empty() {
            return Err(EmailError::Transport(
                "AWS SES response did not contain a MessageId".to_string(),
            ));
        }

        let receipt = EmailReceipt {
            message_id: message_id.to_string(),
            provider: "aws_ses".to_string(),
            accepted_at_ms: millis,
        };
        info!(
            provider = "aws_ses",
            message_id = %receipt.message_id,
            "email accepted by AWS SES"
        );
        Ok(receipt)
    }
}
