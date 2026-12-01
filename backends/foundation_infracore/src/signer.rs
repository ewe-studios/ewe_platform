//! Amazon Web Services (AWS) Signature Version 4 (`SigV4`) signing.
//!
//! WHY: Two crates sign AWS KMS requests. A second copy drifts, and a defect
//! must then be fixed twice.
//!
//! WHAT: [`SigV4`] describes one request. [`sign`] returns the signed date and
//! the `Authorization` header.
//!
//! HOW: The module is pure. It does no I/O, reads no clock and touches no
//! global. The caller passes the timestamp, and the module derives every other
//! value from the request.

use std::fmt::Write as _;

use chrono::{DateTime, Utc};
use hmac::{Hmac, KeyInit as _, Mac as _};
use sha2::{Digest as _, Sha256};

/// The signature algorithm of this module.
const ALGORITHM: &str = "AWS4-HMAC-SHA256";

type HmacSha256 = Hmac<Sha256>;

/// The credentials of one Amazon Web Services (AWS) principal.
#[derive(Debug, Clone, Copy)]
pub struct Credentials<'a> {
    /// The access key identifier.
    pub access_key: &'a str,
    /// The secret access key. Never print it.
    pub secret_key: &'a str,
    /// The session token, when the credentials are temporary. The signer adds
    /// it to the signed headers, and the caller sends it as a header.
    pub session_token: Option<&'a str>,
}

/// One request to sign.
#[derive(Debug, Clone, Copy)]
pub struct SigV4<'a> {
    /// The service name, for example `kms`.
    pub service: &'a str,
    /// The region, for example `us-east-1`.
    pub region: &'a str,
    /// The host of the request, without a scheme. The caller must send the
    /// same value in the `Host` header.
    pub host: &'a str,
    /// The HTTP method, for example `POST`.
    pub method: &'a str,
    /// The canonical path, for example `/`.
    pub path: &'a str,
    /// The canonical query string. The caller sorts and encodes it. It is empty
    /// when the request has no query.
    pub query: &'a str,
    /// The headers to sign, without `host`, `x-amz-date` or the session token.
    /// The signer adds those three.
    pub headers: &'a [(&'a str, &'a str)],
    /// The request body.
    pub body: &'a [u8],
    /// The wall-clock time of the request.
    pub timestamp: DateTime<Utc>,
}

/// A signed request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Signed {
    /// The signed date, the value of the `X-Amz-Date` header.
    pub amz_date: String,
    /// The value of the `Authorization` header.
    pub authorization: String,
}

/// Why a request cannot be signed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// A header name is empty.
    EmptyHeaderName,
    /// A header name holds a newline.
    HeaderNameHasNewline,
    /// A header value holds a newline.
    HeaderValueHasNewline,
    /// The `headers` list repeats the `host` header. The caller passes `host`
    /// in its own field.
    HostInHeaders,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmptyHeaderName => f.write_str("the SigV4 header name is empty"),
            Self::HeaderNameHasNewline => {
                f.write_str("the SigV4 header name holds a newline")
            }
            Self::HeaderValueHasNewline => {
                f.write_str("the SigV4 header value holds a newline")
            }
            Self::HostInHeaders => {
                f.write_str("the SigV4 headers repeat the host header")
            }
        }
    }
}

impl std::error::Error for Error {}

/// Sign `request` with `credentials`.
///
/// # Errors
/// [`Error`] when a header name is empty, a name or value holds a newline, or
/// the headers repeat the `host` header.
pub fn sign(request: &SigV4<'_>, credentials: &Credentials<'_>) -> Result<Signed, Error> {
    let amz_date = request.timestamp.format("%Y%m%dT%H%M%SZ").to_string();
    let date = request.timestamp.format("%Y%m%d").to_string();

    let mut headers: Vec<(String, String)> = Vec::with_capacity(request.headers.len() + 3);
    for (name, value) in request.headers {
        if name.is_empty() {
            return Err(Error::EmptyHeaderName);
        }
        if name.contains('\n') || name.contains('\r') {
            return Err(Error::HeaderNameHasNewline);
        }
        if value.contains('\n') || value.contains('\r') {
            return Err(Error::HeaderValueHasNewline);
        }
        let name = name.to_ascii_lowercase();
        if name == "host" {
            return Err(Error::HostInHeaders);
        }
        headers.push((name, canonical_value(value)));
    }
    if request.host.contains('\n') || request.host.contains('\r') {
        return Err(Error::HeaderValueHasNewline);
    }
    headers.push(("host".to_string(), canonical_value(request.host)));
    headers.push(("x-amz-date".to_string(), amz_date.clone()));
    if let Some(token) = credentials.session_token {
        if token.contains('\n') || token.contains('\r') {
            return Err(Error::HeaderValueHasNewline);
        }
        headers.push((
            "x-amz-security-token".to_string(),
            canonical_value(token),
        ));
    }
    headers.sort_by(|left, right| left.0.cmp(&right.0));

    let mut canonical_headers = String::new();
    for (name, value) in &headers {
        // A write to a `String` cannot fail.
        let _ = writeln!(canonical_headers, "{name}:{value}");
    }
    let signed_headers = headers
        .iter()
        .map(|(name, _)| name.as_str())
        .collect::<Vec<_>>()
        .join(";");
    let payload_hash = hex_lower(&Sha256::digest(request.body));
    let canonical_request = format!(
        "{}\n{}\n{}\n{canonical_headers}\n{signed_headers}\n{payload_hash}",
        request.method, request.path, request.query
    );
    let scope = format!(
        "{date}/{}/{}/aws4_request",
        request.region, request.service
    );
    let string_to_sign = format!(
        "{ALGORITHM}\n{amz_date}\n{scope}\n{}",
        hex_lower(&Sha256::digest(canonical_request.as_bytes()))
    );
    let key = signing_key(
        credentials.secret_key,
        &date,
        request.region,
        request.service,
    );
    let signature = hex_lower(&hmac(&key, string_to_sign.as_bytes()));
    let authorization = format!(
        "{ALGORITHM} Credential={}/{scope}, SignedHeaders={signed_headers}, Signature={signature}",
        credentials.access_key
    );
    Ok(Signed {
        amz_date,
        authorization,
    })
}

/// The canonical form of a header value: trim it and collapse each run of
/// whitespace to one space.
fn canonical_value(value: &str) -> String {
    value.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The signing key of one date, region and service.
fn signing_key(secret_key: &str, date: &str, region: &str, service: &str) -> Vec<u8> {
    let date_key = hmac(
        format!("AWS4{secret_key}").as_bytes(),
        date.as_bytes(),
    );
    let region_key = hmac(&date_key, region.as_bytes());
    let service_key = hmac(&region_key, service.as_bytes());
    hmac(&service_key, b"aws4_request")
}

/// One HMAC-SHA256 value.
fn hmac(key: &[u8], data: &[u8]) -> Vec<u8> {
    let mut mac = HmacSha256::new_from_slice(key).expect("HMAC accepts any key length");
    mac.update(data);
    mac.finalize().into_bytes().to_vec()
}

/// The lowercase hexadecimal text of `bytes`.
fn hex_lower(bytes: &[u8]) -> String {
    bytes
        .iter()
        .fold(String::with_capacity(bytes.len() * 2), |mut out, byte| {
            // A write to a `String` cannot fail.
            let _ = write!(out, "{byte:02x}");
            out
        })
}
