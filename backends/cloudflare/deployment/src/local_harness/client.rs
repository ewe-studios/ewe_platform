//! HTTP client built on `foundation_netio` for local Worker testing.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use foundation_netio::shared::client::body_reader::{
    collect_bytes_bounded, collect_bytes_bounded_strict,
};
use foundation_netio::shared::http::{SendSafeBody, SimpleHeader, SimpleMethod};
use foundation_netio::{DynNetClient, HttpClientBuilder, PreparedRequestBuilder};
use serde::de::DeserializeOwned;
use serde::Serialize;

use crate::local_harness::config::LocalHarnessConfig;
use crate::local_harness::LocalHarnessError;

/// Response returned by [`WorkerHttpClient`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HttpResponse {
    /// Numeric HTTP status code.
    pub status: u16,
    /// Response headers keyed by lowercase header name.
    pub headers: BTreeMap<String, Vec<String>>,
    /// Response body bytes.
    pub body: Vec<u8>,
    /// True when an error response body was capped at `max_error_body_bytes`.
    pub body_truncated: bool,
}

impl HttpResponse {
    /// Return the first value of a response header using case-insensitive lookup.
    #[must_use]
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .get(&name.to_ascii_lowercase())
            .and_then(|values| values.first())
            .map(String::as_str)
    }

    /// Return all values of a response header using case-insensitive lookup.
    #[must_use]
    pub fn header_values(&self, name: &str) -> &[String] {
        self.headers
            .get(&name.to_ascii_lowercase())
            .map_or(&[], Vec::as_slice)
    }

    /// Return the `Location` header value when present.
    #[must_use]
    pub fn location(&self) -> Option<&str> {
        self.header("location")
    }

    /// Return all `Set-Cookie` header values in server order.
    #[must_use]
    pub fn set_cookies(&self) -> &[String] {
        self.header_values("set-cookie")
    }

    /// Return the raw response body bytes.
    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        &self.body
    }

    /// Decode the response body as UTF-8 text.
    ///
    /// # Errors
    /// Returns [`LocalHarnessError::InvalidUtf8`] when the body is not valid UTF-8.
    pub fn text(&self) -> Result<&str, LocalHarnessError> {
        std::str::from_utf8(&self.body).map_err(|err| LocalHarnessError::InvalidUtf8 {
            message: err.to_string(),
        })
    }

    /// Decode the response body as UTF-8, replacing invalid bytes.
    #[must_use]
    pub fn text_lossy(&self) -> String {
        String::from_utf8_lossy(&self.body).into_owned()
    }

    /// Parse the response body as JavaScript Object Notation (JSON).
    ///
    /// # Errors
    /// Returns [`LocalHarnessError::Json`] when deserialization fails.
    pub fn json<T: DeserializeOwned>(&self) -> Result<T, LocalHarnessError> {
        serde_json::from_slice(&self.body).map_err(|err| LocalHarnessError::Json {
            message: err.to_string(),
        })
    }

    /// Return `true` for `2xx` HTTP status codes.
    #[must_use]
    pub fn is_success(&self) -> bool {
        (200..300).contains(&self.status)
    }

    /// Return `true` for `3xx` redirect status codes.
    #[must_use]
    pub fn is_redirect(&self) -> bool {
        (300..400).contains(&self.status)
    }
}

/// Asynchronous HTTP test client targeting one local Worker origin.
///
/// Each instance from [`super::WorkerCluster::client`] starts with an isolated
/// cookie jar. Cloning a client shares that cookie jar.
#[derive(Clone)]
pub struct WorkerHttpClient {
    base_url: String,
    http: DynNetClient,
    request_timeout: Duration,
    max_redirects: u8,
    follow_redirects: bool,
    max_body_bytes: usize,
    max_error_body_bytes: usize,
    default_headers: Vec<(String, String)>,
    cookies: Arc<Mutex<BTreeMap<String, String>>>,
}

impl WorkerHttpClient {
    /// Construct a client targeting `base_url` with caps taken from `config`.
    #[must_use]
    pub fn new(base_url: impl Into<String>, config: &LocalHarnessConfig) -> Self {
        let base_url = base_url.into().trim_end_matches('/').to_string();
        let follow_redirects = true;
        let http = build_net_client(config.request_timeout, follow_redirects, config.max_redirects);
        Self {
            base_url,
            http,
            request_timeout: config.request_timeout,
            max_redirects: config.max_redirects,
            follow_redirects,
            max_body_bytes: config.max_body_bytes,
            max_error_body_bytes: config.max_error_body_bytes,
            default_headers: Vec::new(),
            cookies: Arc::new(Mutex::new(BTreeMap::new())),
        }
    }

    /// Return the normalized base URL for this client.
    #[must_use]
    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    /// Enable or disable automatic redirect following.
    ///
    /// Disable redirect following to assert `302` status codes and `Location`
    /// headers in `OpenID` Connect (OIDC) flows.
    #[must_use]
    pub fn follow_redirects(mut self, follow: bool) -> Self {
        self.follow_redirects = follow;
        self.http = build_net_client(self.request_timeout, follow, self.max_redirects);
        self
    }

    /// Override the maximum redirect hops followed when `follow_redirects` is `true`.
    #[must_use]
    pub fn max_redirects(mut self, max_redirects: u8) -> Self {
        self.max_redirects = max_redirects;
        self.http = build_net_client(self.request_timeout, self.follow_redirects, max_redirects);
        self
    }

    /// Override the per-request HTTP timeout.
    #[must_use]
    pub fn request_timeout(mut self, timeout: Duration) -> Self {
        self.request_timeout = timeout;
        self.http = build_net_client(timeout, self.follow_redirects, self.max_redirects);
        self
    }

    /// Override the maximum byte cap for non-error response bodies.
    #[must_use]
    pub fn max_body_bytes(mut self, limit: usize) -> Self {
        self.max_body_bytes = limit;
        self
    }

    /// Override the maximum byte cap for error response bodies.
    #[must_use]
    pub fn max_error_body_bytes(mut self, limit: usize) -> Self {
        self.max_error_body_bytes = limit;
        self
    }

    /// Append a default header sent with every request.
    #[must_use]
    pub fn default_header(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.default_headers.push((name.into(), value.into()));
        self
    }

    /// Return a snapshot of the cookies stored in this client's jar.
    #[must_use]
    pub fn cookies(&self) -> BTreeMap<String, String> {
        self.cookies
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }

    /// Return one stored cookie value by name.
    #[must_use]
    pub fn cookie(&self, name: &str) -> Option<String> {
        self.cookies
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .get(name)
            .cloned()
    }

    /// Insert or replace a cookie in this client's jar.
    pub fn set_cookie(&self, name: impl Into<String>, value: impl Into<String>) {
        self.cookies
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .insert(name.into(), value.into());
    }

    /// Remove all cookies from this client's jar.
    pub fn clear_cookies(&self) {
        self.cookies
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clear();
    }

    /// Send an HTTP `GET` request.
    ///
    /// # Errors
    /// Returns [`LocalHarnessError`] when the request or bounded body read fails.
    pub async fn get(&self, path: &str) -> Result<HttpResponse, LocalHarnessError> {
        self.get_with_headers(path, &[]).await
    }

    /// Send an HTTP `GET` request with extra headers.
    ///
    /// # Errors
    /// Returns [`LocalHarnessError`] when the request or bounded body read fails.
    pub async fn get_with_headers(
        &self,
        path: &str,
        headers: &[(&str, &str)],
    ) -> Result<HttpResponse, LocalHarnessError> {
        self.request(SimpleMethod::GET, path, headers, None).await
    }

    /// Send an HTTP `POST` request with a JSON body.
    ///
    /// # Errors
    /// Returns [`LocalHarnessError`] when serialization, send, or body reading fails.
    pub async fn post_json<T: Serialize>(
        &self,
        path: &str,
        body: &T,
    ) -> Result<HttpResponse, LocalHarnessError> {
        self.post_json_with_headers(path, body, &[]).await
    }

    /// Send an HTTP `POST` request with a JSON body and extra headers.
    ///
    /// # Errors
    /// Returns [`LocalHarnessError`] when serialization, send, or body reading fails.
    pub async fn post_json_with_headers<T: Serialize>(
        &self,
        path: &str,
        body: &T,
        headers: &[(&str, &str)],
    ) -> Result<HttpResponse, LocalHarnessError> {
        let encoded = serde_json::to_string(body).map_err(|err| LocalHarnessError::Json {
            message: err.to_string(),
        })?;
        let mut merged = Vec::with_capacity(headers.len() + 1);
        merged.push(("content-type", "application/json"));
        merged.extend_from_slice(headers);
        self.request(
            SimpleMethod::POST,
            path,
            &merged,
            Some(SendSafeBody::Text(encoded)),
        )
        .await
    }

    /// Send an HTTP `POST` request with an `application/x-www-form-urlencoded` body.
    ///
    /// # Errors
    /// Returns [`LocalHarnessError`] when the request or bounded body read fails.
    pub async fn post_form<K, V>(
        &self,
        path: &str,
        fields: &[(K, V)],
    ) -> Result<HttpResponse, LocalHarnessError>
    where
        K: AsRef<str>,
        V: AsRef<str>,
    {
        self.post_form_with_headers(path, fields, &[]).await
    }

    /// Send an HTTP `POST` request with a form body and extra headers.
    ///
    /// # Errors
    /// Returns [`LocalHarnessError`] when the request or bounded body read fails.
    pub async fn post_form_with_headers<K, V>(
        &self,
        path: &str,
        fields: &[(K, V)],
        headers: &[(&str, &str)],
    ) -> Result<HttpResponse, LocalHarnessError>
    where
        K: AsRef<str>,
        V: AsRef<str>,
    {
        let encoded = encode_form(fields);
        let mut merged = Vec::with_capacity(headers.len() + 1);
        merged.push(("content-type", "application/x-www-form-urlencoded"));
        merged.extend_from_slice(headers);
        self.request(
            SimpleMethod::POST,
            path,
            &merged,
            Some(SendSafeBody::Text(encoded)),
        )
        .await
    }

    /// Send an HTTP `PUT` request with a JSON body.
    ///
    /// # Errors
    /// Returns [`LocalHarnessError`] when serialization, send, or body reading fails.
    pub async fn put_json<T: Serialize>(
        &self,
        path: &str,
        body: &T,
    ) -> Result<HttpResponse, LocalHarnessError> {
        self.put_json_with_headers(path, body, &[]).await
    }

    /// Send an HTTP `PUT` request with a JSON body and extra headers.
    ///
    /// # Errors
    /// Returns [`LocalHarnessError`] when serialization, send, or body reading fails.
    pub async fn put_json_with_headers<T: Serialize>(
        &self,
        path: &str,
        body: &T,
        headers: &[(&str, &str)],
    ) -> Result<HttpResponse, LocalHarnessError> {
        let encoded = serde_json::to_string(body).map_err(|err| LocalHarnessError::Json {
            message: err.to_string(),
        })?;
        let mut merged = Vec::with_capacity(headers.len() + 1);
        merged.push(("content-type", "application/json"));
        merged.extend_from_slice(headers);
        self.request(
            SimpleMethod::PUT,
            path,
            &merged,
            Some(SendSafeBody::Text(encoded)),
        )
        .await
    }

    /// Send an HTTP `DELETE` request.
    ///
    /// # Errors
    /// Returns [`LocalHarnessError`] when the request or bounded body read fails.
    pub async fn delete(&self, path: &str) -> Result<HttpResponse, LocalHarnessError> {
        self.delete_with_headers(path, &[]).await
    }

    /// Send an HTTP `DELETE` request with extra headers.
    ///
    /// # Errors
    /// Returns [`LocalHarnessError`] when the request or bounded body read fails.
    pub async fn delete_with_headers(
        &self,
        path: &str,
        headers: &[(&str, &str)],
    ) -> Result<HttpResponse, LocalHarnessError> {
        self.request(SimpleMethod::DELETE, path, headers, None)
            .await
    }

    /// Send an arbitrary HTTP request and store any returned `Set-Cookie` headers.
    ///
    /// Note: when `follow_redirects` is `true`, `foundation_netio` returns only
    /// the final response headers. Disable redirect following to capture
    /// cookies set on intermediate `3xx` responses.
    ///
    /// # Errors
    /// Returns [`LocalHarnessError`] when building, sending, or reading fails.
    pub async fn request(
        &self,
        method: SimpleMethod,
        path: &str,
        headers: &[(&str, &str)],
        body: Option<SendSafeBody>,
    ) -> Result<HttpResponse, LocalHarnessError> {
        let url = resolve_url(&self.base_url, path);

        let mut builder =
            PreparedRequestBuilder::new(method, &url).map_err(|err| LocalHarnessError::Http {
                message: format!("invalid request URL {url}: {err}"),
            })?;

        let has_explicit_cookie = headers
            .iter()
            .any(|(name, _)| name.eq_ignore_ascii_case("cookie"));

        let mut content_length: Option<usize> = None;
        if let Some(payload) = body {
            content_length = match &payload {
                SendSafeBody::Text(text) => Some(text.len()),
                SendSafeBody::Bytes(bytes) => Some(bytes.len()),
                _ => None,
            };
            builder = builder.body(payload);
        }

        if let Some(len) = content_length {
            let has_explicit_len = headers
                .iter()
                .any(|(name, _)| name.eq_ignore_ascii_case("content-length"));
            if !has_explicit_len {
                builder = builder.header(SimpleHeader::CONTENT_LENGTH, len.to_string());
            }
        }

        for (name, value) in &self.default_headers {
            builder = builder.header(SimpleHeader::custom(name.as_str()), value.as_str());
        }

        if !has_explicit_cookie {
            if let Some(cookie_header) = self.cookie_header() {
                builder = builder.header(SimpleHeader::COOKIE, cookie_header);
            }
        }

        for (name, value) in headers {
            builder = builder.header(SimpleHeader::custom(*name), *value);
        }

        let response =
            self.http
                .send_async(builder.build())
                .await
                .map_err(|err| LocalHarnessError::Http {
                    message: err.to_string(),
                })?;

        let (status, raw_headers, async_body) = response.into_async_parts();
        let status_code = u16::try_from(status.into_usize()).unwrap_or(0);

        let mut normalized_headers: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for (name, values) in raw_headers {
            normalized_headers
                .entry(name.to_string().to_ascii_lowercase())
                .or_default()
                .extend(values);
        }

        if let Some(set_cookies) = normalized_headers.get("set-cookie") {
            self.apply_set_cookies(set_cookies);
        }

        let (bytes, body_truncated) = if status_code >= 400 {
            let read_limit = self.max_error_body_bytes.saturating_add(1);
            let mut data = collect_bytes_bounded(async_body, read_limit).await;
            let truncated = data.len() > self.max_error_body_bytes;
            if truncated {
                data.truncate(self.max_error_body_bytes);
            }
            (data, truncated)
        } else {
            let data = collect_bytes_bounded_strict(async_body, self.max_body_bytes)
                .await
                .map_err(|err| match err {
                    foundation_netio::shared::client::body_reader::SimpleResponseError::BodyTooLarge { limit } => {
                        LocalHarnessError::ResponseTooLarge { limit }
                    }
                    other => LocalHarnessError::Http {
                        message: other.to_string(),
                    },
                })?;
            (data, false)
        };

        Ok(HttpResponse {
            status: status_code,
            headers: normalized_headers,
            body: bytes,
            body_truncated,
        })
    }

    fn cookie_header(&self) -> Option<String> {
        let jar = self
            .cookies
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if jar.is_empty() {
            return None;
        }
        let encoded = jar
            .iter()
            .map(|(name, value)| format!("{name}={value}"))
            .collect::<Vec<_>>()
            .join("; ");
        Some(encoded)
    }

    fn apply_set_cookies(&self, headers: &[String]) {
        let mut jar = self
            .cookies
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        for header in headers {
            let mut parts = header.split(';');
            let Some(pair) = parts.next() else {
                continue;
            };
            let Some((raw_name, raw_value)) = pair.split_once('=') else {
                continue;
            };
            let name = raw_name.trim();
            if name.is_empty() {
                continue;
            }
            let value = raw_value.trim();
            let expired = parts.any(|attr| {
                attr.trim()
                    .split_once('=')
                    .is_some_and(|(key, val)| {
                        key.trim().eq_ignore_ascii_case("max-age")
                            && val.trim().parse::<i64>().is_ok_and(|secs| secs <= 0)
                    })
            });
            if value.is_empty() || expired {
                jar.remove(name);
            } else {
                jar.insert(name.to_string(), value.to_string());
            }
        }
    }
}

fn build_net_client(request_timeout: Duration, follow_redirects: bool, max_redirects: u8) -> DynNetClient {
    HttpClientBuilder::new()
        .connect_timeout(request_timeout)
        .read_timeout(request_timeout)
        .ttfb_timeout(request_timeout)
        .expect_continue(false)
        .follow_other_redirects_response(follow_redirects)
        .max_redirects(max_redirects)
        .build()
}

fn resolve_url(base_url: &str, path: &str) -> String {
    if path.starts_with("http://") || path.starts_with("https://") {
        path.to_string()
    } else if path.starts_with('/') {
        format!("{base_url}{path}")
    } else {
        format!("{base_url}/{path}")
    }
}

fn encode_form<K, V>(fields: &[(K, V)]) -> String
where
    K: AsRef<str>,
    V: AsRef<str>,
{
    fn encode_component(value: &str) -> String {
        let mut out = String::with_capacity(value.len());
        for byte in value.bytes() {
            match byte {
                b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                    out.push(char::from(byte));
                }
                b' ' => out.push('+'),
                other => {
                    let _ = write!(out, "%{other:02X}");
                }
            }
        }
        out
    }

    fields
        .iter()
        .map(|(k, v)| format!("{}={}", encode_component(k.as_ref()), encode_component(v.as_ref())))
        .collect::<Vec<_>>()
        .join("&")
}
