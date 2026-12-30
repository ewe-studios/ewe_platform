//! Core email address, message, limit, and receipt types.

use std::collections::BTreeMap;

use foundation_context::Ctx;
use serde::{Deserialize, Serialize};

use crate::error::EmailError;

/// Default maximum recipients across `to`, `cc`, and `bcc`.
///
/// This matches the 50-recipient limit of Cloudflare Email Sending and
/// Amazon Web Services (AWS) Simple Email Service (SES).
const DEFAULT_MAX_RECIPIENTS: usize = 50;

/// Default maximum subject length in bytes.
///
/// This matches the 998-byte line limit in Request for Comments (RFC) 5322,
/// section 2.1.1, excluding carriage return and line feed bytes.
const DEFAULT_MAX_SUBJECT_BYTES: usize = 998;

/// Default maximum combined length of `text` and `html` bodies in bytes.
///
/// This matches the 10 mebibyte (MiB) message size limit of AWS SES `SendEmail`.
const DEFAULT_MAX_BODY_BYTES: usize = 10 * 1024 * 1024;

/// Default maximum bytes read from a provider error response body.
///
/// This matches the 64 kibibyte (KiB) error body bound in
/// `foundation_deployment` and is comparable to nginx proxy buffers.
const DEFAULT_MAX_ERROR_BODY_BYTES: usize = 64 * 1024;

/// Default Hypertext Transfer Protocol (HTTP) request timeout in milliseconds.
///
/// This matches the 30-second default used by common outbound HTTP clients.
const DEFAULT_REQUEST_TIMEOUT_MS: u64 = 30_000;

/// Configurable size and timeout limits for email validation and HTTP calls.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EmailLimits {
    /// Maximum total recipients across `to`, `cc`, and `bcc`.
    pub max_recipients: usize,
    /// Maximum UTF-8 byte length of `subject`.
    pub max_subject_bytes: usize,
    /// Maximum combined UTF-8 byte length of `text` and `html`.
    pub max_body_bytes: usize,
    /// Maximum bytes read from a non-2xx HTTP error response body.
    pub max_error_body_bytes: usize,
    /// HTTP request timeout in milliseconds for host client configuration.
    pub request_timeout_ms: u64,
}

impl Default for EmailLimits {
    fn default() -> Self {
        Self {
            max_recipients: DEFAULT_MAX_RECIPIENTS,
            max_subject_bytes: DEFAULT_MAX_SUBJECT_BYTES,
            max_body_bytes: DEFAULT_MAX_BODY_BYTES,
            max_error_body_bytes: DEFAULT_MAX_ERROR_BODY_BYTES,
            request_timeout_ms: DEFAULT_REQUEST_TIMEOUT_MS,
        }
    }
}

impl EmailLimits {
    /// Sets [`Self::max_recipients`].
    #[must_use]
    pub fn with_max_recipients(mut self, max_recipients: usize) -> Self {
        self.max_recipients = max_recipients;
        self
    }

    /// Sets [`Self::max_subject_bytes`].
    #[must_use]
    pub fn with_max_subject_bytes(mut self, max_subject_bytes: usize) -> Self {
        self.max_subject_bytes = max_subject_bytes;
        self
    }

    /// Sets [`Self::max_body_bytes`].
    #[must_use]
    pub fn with_max_body_bytes(mut self, max_body_bytes: usize) -> Self {
        self.max_body_bytes = max_body_bytes;
        self
    }

    /// Sets [`Self::max_error_body_bytes`].
    #[must_use]
    pub fn with_max_error_body_bytes(mut self, max_error_body_bytes: usize) -> Self {
        self.max_error_body_bytes = max_error_body_bytes;
        self
    }

    /// Sets [`Self::request_timeout_ms`].
    #[must_use]
    pub fn with_request_timeout_ms(mut self, request_timeout_ms: u64) -> Self {
        self.request_timeout_ms = request_timeout_ms;
        self
    }
}

/// An email address with an optional display name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EmailAddress {
    /// Mailbox address in `local@domain` form.
    pub email: String,
    /// Optional human-readable display name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

impl EmailAddress {
    /// Creates an address with no display name.
    #[must_use]
    pub fn new(email: impl Into<String>) -> Self {
        Self {
            email: email.into(),
            name: None,
        }
    }

    /// Sets the optional display name.
    #[must_use]
    pub fn with_name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Validates the address and display name against syntax and injection rules.
    ///
    /// # Errors
    ///
    /// Returns [`EmailError::InvalidMessage`] when the address is empty, lacks
    /// valid `local@domain` structure, contains whitespace, or holds header
    /// injection control characters.
    pub fn validate(&self, label: &str) -> Result<(), EmailError> {
        let email = self.email.trim();
        if email.is_empty() {
            return Err(EmailError::InvalidMessage(format!(
                "{label} email address is empty"
            )));
        }
        if contains_header_control(&self.email) {
            return Err(EmailError::InvalidMessage(format!(
                "{label} email address contains control characters"
            )));
        }
        if self.email.chars().any(char::is_whitespace) {
            return Err(EmailError::InvalidMessage(format!(
                "{label} email address contains whitespace"
            )));
        }
        let Some((local, domain)) = self.email.split_once('@') else {
            return Err(EmailError::InvalidMessage(format!(
                "{label} email address must contain '@'"
            )));
        };
        if local.is_empty() || domain.is_empty() || domain.contains('@') {
            return Err(EmailError::InvalidMessage(format!(
                "{label} email address must have non-empty local and domain parts"
            )));
        }
        if let Some(name) = &self.name {
            if contains_header_control(name) {
                return Err(EmailError::InvalidMessage(format!(
                    "{label} display name contains control characters"
                )));
            }
        }
        Ok(())
    }

    /// Formats the address for headers that accept `Name <local@domain>`.
    #[must_use]
    pub fn format_rfc5322(&self) -> String {
        match self.name.as_deref().map(str::trim) {
            Some(name) if !name.is_empty() => {
                let escaped = name.replace('\\', "\\\\").replace('"', "\\\"");
                format!("\"{escaped}\" <{}>", self.email)
            }
            _ => self.email.clone(),
        }
    }
}

/// A transactional email message ready for validation and delivery.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EmailMessage {
    /// Sender address.
    pub from: EmailAddress,
    /// Primary recipients. At least one recipient is required.
    pub to: Vec<EmailAddress>,
    /// Carbon-copy recipients.
    #[serde(default)]
    pub cc: Vec<EmailAddress>,
    /// Blind carbon-copy recipients.
    #[serde(default)]
    pub bcc: Vec<EmailAddress>,
    /// Optional reply-to address.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_to: Option<EmailAddress>,
    /// Message subject line.
    pub subject: String,
    /// Optional plain-text message body.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// Optional Hypertext Markup Language (HTML) message body.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub html: Option<String>,
    /// Optional idempotency key forwarded by providers that support it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub idempotency_key: Option<String>,
    /// Additional message headers.
    #[serde(default)]
    pub headers: BTreeMap<String, String>,
}

impl EmailMessage {
    /// Creates a message with required sender, primary recipients, and subject.
    #[must_use]
    pub fn new(
        from: EmailAddress,
        to: impl IntoIterator<Item = EmailAddress>,
        subject: impl Into<String>,
    ) -> Self {
        Self {
            from,
            to: to.into_iter().collect(),
            cc: Vec::new(),
            bcc: Vec::new(),
            reply_to: None,
            subject: subject.into(),
            text: None,
            html: None,
            idempotency_key: None,
            headers: BTreeMap::new(),
        }
    }

    /// Sets the carbon-copy recipient list.
    #[must_use]
    pub fn with_cc(mut self, cc: impl IntoIterator<Item = EmailAddress>) -> Self {
        self.cc = cc.into_iter().collect();
        self
    }

    /// Sets the blind carbon-copy recipient list.
    #[must_use]
    pub fn with_bcc(mut self, bcc: impl IntoIterator<Item = EmailAddress>) -> Self {
        self.bcc = bcc.into_iter().collect();
        self
    }

    /// Sets the optional reply-to address.
    #[must_use]
    pub fn with_reply_to(mut self, reply_to: EmailAddress) -> Self {
        self.reply_to = Some(reply_to);
        self
    }

    /// Sets the plain-text body.
    #[must_use]
    pub fn with_text(mut self, text: impl Into<String>) -> Self {
        self.text = Some(text.into());
        self
    }

    /// Sets the HTML body.
    #[must_use]
    pub fn with_html(mut self, html: impl Into<String>) -> Self {
        self.html = Some(html.into());
        self
    }

    /// Sets the optional idempotency key.
    #[must_use]
    pub fn with_idempotency_key(mut self, key: impl Into<String>) -> Self {
        self.idempotency_key = Some(key.into());
        self
    }

    /// Inserts one custom header.
    #[must_use]
    pub fn with_header(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.headers.insert(name.into(), value.into());
        self
    }

    /// Replaces the custom header map.
    #[must_use]
    pub fn with_headers(mut self, headers: BTreeMap<String, String>) -> Self {
        self.headers = headers;
        self
    }

    /// Returns the total recipient count across `to`, `cc`, and `bcc`.
    #[must_use]
    pub fn total_recipients(&self) -> usize {
        self.to
            .len()
            .saturating_add(self.cc.len())
            .saturating_add(self.bcc.len())
    }

    /// Validates this message against required fields, injection rules, and `limits`.
    ///
    /// # Errors
    ///
    /// Returns [`EmailError::InvalidMessage`] when any field is missing,
    /// malformed, unsafe for headers, or exceeds `limits`.
    pub fn validate(&self, limits: &EmailLimits) -> Result<(), EmailError> {
        self.from.validate("from")?;
        if self.to.is_empty() {
            return Err(EmailError::InvalidMessage(
                "at least one 'to' recipient is required".to_string(),
            ));
        }
        let recipient_count = self.total_recipients();
        if recipient_count > limits.max_recipients {
            return Err(EmailError::InvalidMessage(format!(
                "recipient count {recipient_count} exceeds limit {}",
                limits.max_recipients
            )));
        }
        for addr in &self.to {
            addr.validate("to")?;
        }
        for addr in &self.cc {
            addr.validate("cc")?;
        }
        for addr in &self.bcc {
            addr.validate("bcc")?;
        }
        if let Some(reply_to) = &self.reply_to {
            reply_to.validate("reply_to")?;
        }
        if self.subject.trim().is_empty() {
            return Err(EmailError::InvalidMessage("subject is empty".to_string()));
        }
        if contains_header_control(&self.subject) {
            return Err(EmailError::InvalidMessage(
                "subject contains control characters".to_string(),
            ));
        }
        if self.subject.len() > limits.max_subject_bytes {
            return Err(EmailError::InvalidMessage(format!(
                "subject length {} exceeds limit {}",
                self.subject.len(),
                limits.max_subject_bytes
            )));
        }
        let text_len = self.text.as_deref().map_or(0, str::len);
        let html_len = self.html.as_deref().map_or(0, str::len);
        if text_len == 0 && html_len == 0 {
            return Err(EmailError::InvalidMessage(
                "at least one of 'text' or 'html' body must be non-empty".to_string(),
            ));
        }
        let body_len = text_len.saturating_add(html_len);
        if body_len > limits.max_body_bytes {
            return Err(EmailError::InvalidMessage(format!(
                "body length {body_len} exceeds limit {}",
                limits.max_body_bytes
            )));
        }
        if let Some(key) = &self.idempotency_key {
            if key.trim().is_empty() || contains_header_control(key) {
                return Err(EmailError::InvalidMessage(
                    "idempotency_key is empty or contains control characters".to_string(),
                ));
            }
        }
        for (name, value) in &self.headers {
            if name.trim().is_empty() || contains_header_control(name) || name.contains(':') {
                return Err(EmailError::InvalidMessage(
                    "header name is empty or contains invalid characters".to_string(),
                ));
            }
            if contains_header_control(value) {
                return Err(EmailError::InvalidMessage(
                    "header value contains control characters".to_string(),
                ));
            }
        }
        Ok(())
    }
}

/// Receipt returned after a provider accepts a message.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EmailReceipt {
    /// Provider message identifier or generated context identifier.
    pub message_id: String,
    /// Name of the provider backend that accepted the message.
    pub provider: String,
    /// Acceptance timestamp in Unix epoch milliseconds from the context clock.
    pub accepted_at_ms: i64,
}

/// Returns `true` when `value` contains carriage return, line feed, or NUL.
pub(crate) fn contains_header_control(value: &str) -> bool {
    value.bytes().any(|b| matches!(b, b'\r' | b'\n' | b'\0'))
}

/// Reads the current wall-clock timestamp in Unix epoch milliseconds from `ctx`.
pub(crate) fn accepted_at_ms(ctx: &Ctx) -> Result<i64, EmailError> {
    let clock = ctx
        .try_clock()
        .ok_or_else(|| EmailError::MissingContext("context has no clock".to_string()))?;
    Ok(foundation_compact::time::unix_millis(clock.wall_now()))
}

/// Generates a message identifier from the [`foundation_context::env::IdSource`] in `ctx`.
pub(crate) fn next_message_id(ctx: &Ctx) -> Result<String, EmailError> {
    let env = ctx
        .env()
        .ok_or_else(|| EmailError::MissingContext("context has no Env ID source".to_string()))?;
    Ok(env.ids().next_id().to_string())
}
