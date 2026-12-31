//! Shared Hypertext Transfer Protocol (HTTP) helpers for email providers.

use foundation_core::url::Uri;
use foundation_netio::shared::client::body_reader::{collect_bytes_async, collect_bytes_bounded};
use foundation_netio::shared::http::SimpleHeader;
use foundation_netio::{DynNetClient, PreparedRequestBuilder};
use tracing::{debug, warn};

use crate::error::EmailError;
use crate::types::contains_header_control;

/// Validates an HTTP or HTTPS base URL and returns it without trailing slashes.
pub(crate) fn validate_http_base_url(raw: &str, label: &str) -> Result<String, EmailError> {
    if contains_header_control(raw) {
        return Err(EmailError::InvalidConfig(format!(
            "{label} must not contain control characters"
        )));
    }
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(EmailError::InvalidConfig(format!(
            "{label} must be a non-empty HTTP or HTTPS URL"
        )));
    }
    let uri = Uri::parse(trimmed)
        .map_err(|err| EmailError::InvalidConfig(format!("invalid {label} URL: {err}")))?;
    let scheme = uri.scheme().as_str();
    if scheme != "http" && scheme != "https" {
        return Err(EmailError::InvalidConfig(format!(
            "{label} must use the http or https scheme"
        )));
    }
    if uri.host_str().is_none() {
        return Err(EmailError::InvalidConfig(format!(
            "{label} must include a host"
        )));
    }
    if uri.query().is_some() || uri.fragment().is_some() {
        return Err(EmailError::InvalidConfig(format!(
            "{label} must not include a query or fragment"
        )));
    }
    Ok(trimmed.trim_end_matches('/').to_string())
}

/// Validates an HTTP or HTTPS origin URL and returns `(origin, canonical_host)`.
#[cfg(feature = "aws-ses")]
pub(crate) fn validate_http_origin(raw: &str, label: &str) -> Result<(String, String), EmailError> {
    let origin = validate_http_base_url(raw, label)?;
    let uri = Uri::parse(&origin)
        .map_err(|err| EmailError::InvalidConfig(format!("invalid {label} URL: {err}")))?;
    let path = uri.path();
    if !path.is_empty() && path != "/" {
        return Err(EmailError::InvalidConfig(format!(
            "{label} must be an origin with no path"
        )));
    }
    let host_name = uri
        .host_str()
        .ok_or_else(|| EmailError::InvalidConfig(format!("{label} must include a host")))?;
    let canonical_host = match uri.port() {
        Some(port) => format!("{host_name}:{port}"),
        None => host_name,
    };
    Ok((origin, canonical_host))
}

/// Sends a JavaScript Object Notation (JSON) POST request over `http`.
///
/// Checks the HTTP status before reading the body. Non-2xx responses read at
/// most `max_error_body_bytes` bytes.
pub(crate) async fn post_json(
    http: &DynNetClient,
    url: &str,
    headers: &[(SimpleHeader, String)],
    body: String,
    max_error_body_bytes: usize,
    provider: &str,
) -> Result<(u16, String), EmailError> {
    let mut builder = PreparedRequestBuilder::post(url)
        .map_err(|err| EmailError::InvalidConfig(format!("invalid request URL: {err}")))?;
    let has_content_type = headers
        .iter()
        .any(|(name, _)| *name == SimpleHeader::CONTENT_TYPE);
    if !has_content_type {
        builder = builder.header(SimpleHeader::CONTENT_TYPE, "application/json");
    }
    builder = builder.header(SimpleHeader::ACCEPT, "application/json");
    for (name, value) in headers {
        builder = builder.header(name.clone(), value.clone());
    }
    let request = builder.body_text(body).build();

    debug!(provider, "sending email HTTP POST request");
    let response = http
        .send_async(request)
        .await
        .map_err(|err| EmailError::Transport(format!("{provider} request failed: {err}")))?;

    let status_usize: usize = response.get_status().into();
    let status = u16::try_from(status_usize).unwrap_or(500);
    if !(200..=299).contains(&status_usize) {
        let error_bytes =
            collect_bytes_bounded(response.take_async_body(), max_error_body_bytes).await;
        let error_body = String::from_utf8_lossy(&error_bytes).into_owned();
        warn!(
            provider,
            status,
            error_body_bytes = error_bytes.len(),
            "email provider rejected request"
        );
        return Err(EmailError::ProviderRejected {
            status,
            body: error_body,
        });
    }

    let ok_bytes = collect_bytes_async(response.take_async_body())
        .await
        .map_err(|err| {
            EmailError::Transport(format!("failed to read {provider} response: {err}"))
        })?;
    Ok((status, String::from_utf8_lossy(&ok_bytes).into_owned()))
}
