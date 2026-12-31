//! Structured errors and secret redaction for the Agent Client Protocol (ACP) provider.

use std::collections::BTreeSet;

use derive_more::{Display, Error};

use crate::errors::{GenerationError, ModelProviderErrors};

/// Structured error categories for the Agent Client Protocol (ACP) provider.
#[derive(Debug, Clone, PartialEq, Eq, Display, Error)]
pub enum AcpError {
    /// Configuration failed preflight validation.
    #[display("invalid ACP configuration: {message}")]
    InvalidConfig { message: String },

    /// Explicit authentication mode is missing or invalid.
    #[display("invalid ACP authentication: {message}")]
    InvalidAuth { message: String },

    /// Caller or configuration tried to read local command line interface (CLI) credentials or keychains.
    #[display("forbidden local credential store read: {message}")]
    ForbiddenCredentialRead { message: String },

    /// Peer violated the Agent Client Protocol (ACP) lifecycle or payload schema.
    #[display("ACP protocol violation: {message}")]
    ProtocolViolation { message: String },

    /// Framing decoder received malformed wire bytes.
    #[display("ACP framing error: {message}")]
    FramingError { message: String },

    /// Incoming or outgoing frame exceeded the configured byte limit.
    #[display("ACP frame size {actual} bytes exceeds limit {limit} bytes")]
    FrameTooLarge { actual: usize, limit: usize },

    /// Remote harness returned a JavaScript Object Notation Remote Procedure Call (JSON-RPC) 2.0 error.
    #[display("ACP JSON-RPC error {code}: {message}")]
    JsonRpc { code: i64, message: String },

    /// Subprocess or transport input/output (I/O) failed.
    #[display("ACP transport error: {message}")]
    Transport { message: String },

    /// Operation exceeded the configured timeout limit.
    #[display("ACP {phase} timed out after {timeout_ms} ms")]
    Timeout { phase: String, timeout_ms: u64 },

    /// Caller cancelled the active ACP session or dropped the stream.
    #[display("ACP session cancelled: {message}")]
    Cancelled { message: String },

    /// Child harness process exited unexpectedly with captured redacted stderr diagnostics.
    #[display("ACP process exited with status {code:?}: {stderr}")]
    ProcessExit { code: Option<i32>, stderr: String },

    /// Standard input and output (`stdio`) child processes do not exist on this target platform.
    #[display("ACP stdio transport is unsupported on this platform: {message}")]
    UnsupportedPlatform { message: String },
}

impl From<AcpError> for GenerationError {
    fn from(error: AcpError) -> Self {
        GenerationError::Backend(error.to_string())
    }
}

impl From<AcpError> for ModelProviderErrors {
    fn from(error: AcpError) -> Self {
        ModelProviderErrors::FailedFetching(Box::new(error))
    }
}

/// Scrubs configured secrets, encoded forms, sensitive headers, and sensitive query parameters.
#[derive(Debug, Clone)]
pub struct AcpRedactor {
    min_secret_len: usize,
    replacement: String,
    patterns: Vec<String>,
    sensitive_keys: BTreeSet<String>,
}

impl AcpRedactor {
    /// Creates a new redactor with the configured minimum secret length threshold.
    #[must_use]
    pub fn new(min_secret_len: usize) -> Self {
        let mut sensitive_keys = BTreeSet::new();
        for key in [
            "authorization",
            "proxy-authorization",
            "cookie",
            "x-api-key",
            "api-key",
            "api_key",
            "apikey",
            "access_token",
            "token",
            "secret",
            "password",
        ] {
            sensitive_keys.insert(key.to_string());
        }
        Self {
            min_secret_len: min_secret_len.max(1),
            replacement: String::from("<redacted>"),
            patterns: Vec::new(),
            sensitive_keys,
        }
    }

    /// Registers one secret value and derives its raw, percent-encoded, Base64, and escaped forms.
    pub fn add_secret(&mut self, secret: &str) {
        if secret.chars().count() < self.min_secret_len {
            return;
        }
        let mut candidates = BTreeSet::new();
        candidates.insert(secret.to_string());
        candidates.insert(percent_encode(secret, true));
        candidates.insert(percent_encode(secret, false));
        candidates.insert(base64_encode(secret.as_bytes(), false, true));
        candidates.insert(base64_encode(secret.as_bytes(), false, false));
        candidates.insert(base64_encode(secret.as_bytes(), true, true));
        candidates.insert(base64_encode(secret.as_bytes(), true, false));
        if let Ok(quoted) = serde_json::to_string(secret) {
            if let Some(inner) = quoted.strip_prefix('"').and_then(|s| s.strip_suffix('"')) {
                candidates.insert(inner.to_string());
            }
        }
        for candidate in candidates {
            if candidate.len() >= self.min_secret_len && !self.patterns.contains(&candidate) {
                self.patterns.push(candidate);
            }
        }
        self.patterns
            .sort_by(|a, b| b.len().cmp(&a.len()).then_with(|| a.cmp(b)));
    }

    /// Redacts secrets, bearer tokens, sensitive headers, and sensitive query parameters from `input`.
    #[must_use]
    pub fn redact(&self, input: &str) -> String {
        let mut text = self.scrub_headers(input);
        text = self.scrub_query_params(&text);
        text = scrub_bearer_tokens(&text, &self.replacement);
        for pattern in &self.patterns {
            if text.contains(pattern.as_str()) {
                text = text.replace(pattern.as_str(), &self.replacement);
            }
        }
        text
    }

    /// Redacts any secret strings inside an [`AcpError`].
    #[must_use]
    pub fn redact_error(&self, error: AcpError) -> AcpError {
        match error {
            AcpError::InvalidConfig { message } => AcpError::InvalidConfig {
                message: self.redact(&message),
            },
            AcpError::InvalidAuth { message } => AcpError::InvalidAuth {
                message: self.redact(&message),
            },
            AcpError::ForbiddenCredentialRead { message } => AcpError::ForbiddenCredentialRead {
                message: self.redact(&message),
            },
            AcpError::ProtocolViolation { message } => AcpError::ProtocolViolation {
                message: self.redact(&message),
            },
            AcpError::FramingError { message } => AcpError::FramingError {
                message: self.redact(&message),
            },
            AcpError::FrameTooLarge { actual, limit } => AcpError::FrameTooLarge { actual, limit },
            AcpError::JsonRpc { code, message } => AcpError::JsonRpc {
                code,
                message: self.redact(&message),
            },
            AcpError::Transport { message } => AcpError::Transport {
                message: self.redact(&message),
            },
            AcpError::Timeout { phase, timeout_ms } => AcpError::Timeout { phase, timeout_ms },
            AcpError::Cancelled { message } => AcpError::Cancelled {
                message: self.redact(&message),
            },
            AcpError::ProcessExit { code, stderr } => AcpError::ProcessExit {
                code,
                stderr: self.redact(&stderr),
            },
            AcpError::UnsupportedPlatform { message } => AcpError::UnsupportedPlatform {
                message: self.redact(&message),
            },
        }
    }

    fn scrub_headers(&self, input: &str) -> String {
        let mut out = input.to_string();
        for key in &self.sensitive_keys {
            out = scrub_key_value(&out, key, &self.replacement);
        }
        out
    }

    fn scrub_query_params(&self, input: &str) -> String {
        let mut out = input.to_string();
        for key in &self.sensitive_keys {
            out = scrub_query_param(&out, key, &self.replacement);
        }
        out
    }
}

fn percent_encode(input: &str, uppercase: bool) -> String {
    let mut encoded = String::with_capacity(input.len() * 3);
    for &byte in input.as_bytes() {
        let unreserved = byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~');
        if unreserved {
            encoded.push(char::from(byte));
        } else {
            encoded.push('%');
            encoded.push(hex_nibble(byte >> 4, uppercase));
            encoded.push(hex_nibble(byte & 0x0f, uppercase));
        }
    }
    encoded
}

fn hex_nibble(nibble: u8, uppercase: bool) -> char {
    match nibble {
        0..=9 => char::from(b'0' + nibble),
        10..=15 => char::from((if uppercase { b'A' } else { b'a' }) + (nibble - 10)),
        _ => '0',
    }
}

fn base64_encode(input: &[u8], url_safe: bool, padded: bool) -> String {
    const STD: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    const URL: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let alphabet = if url_safe { URL } else { STD };
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    for chunk in input.chunks(3) {
        let b0 = u32::from(chunk[0]);
        let b1 = if chunk.len() > 1 {
            u32::from(chunk[1])
        } else {
            0
        };
        let b2 = if chunk.len() > 2 {
            u32::from(chunk[2])
        } else {
            0
        };
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(char::from(alphabet[((triple >> 18) & 0x3f) as usize]));
        out.push(char::from(alphabet[((triple >> 12) & 0x3f) as usize]));
        if chunk.len() > 1 {
            out.push(char::from(alphabet[((triple >> 6) & 0x3f) as usize]));
        } else if padded {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(char::from(alphabet[(triple & 0x3f) as usize]));
        } else if padded {
            out.push('=');
        }
    }
    out
}

fn scrub_key_value(input: &str, key_lower: &str, replacement: &str) -> String {
    let mut result = String::with_capacity(input.len());
    let lower = input.to_ascii_lowercase();
    let bytes = input.as_bytes();
    let key_len = key_lower.len();
    let mut cursor = 0usize;

    while cursor < input.len() {
        let Some(rel_idx) = lower[cursor..].find(key_lower) else {
            result.push_str(&input[cursor..]);
            break;
        };
        let match_start = cursor + rel_idx;
        let match_end = match_start + key_len;
        let boundary_before = match_start == 0
            || !(bytes[match_start - 1].is_ascii_alphanumeric()
                || matches!(bytes[match_start - 1], b'-' | b'_'));
        if !boundary_before {
            result.push_str(&input[cursor..match_end]);
            cursor = match_end;
            continue;
        }
        let mut idx = match_end;
        if idx < bytes.len() && bytes[idx] == b'"' {
            idx += 1;
        }
        while idx < bytes.len() && bytes[idx].is_ascii_whitespace() {
            idx += 1;
        }
        if idx >= bytes.len() || (bytes[idx] != b':' && bytes[idx] != b'=') {
            result.push_str(&input[cursor..match_end]);
            cursor = match_end;
            continue;
        }
        idx += 1;
        while idx < bytes.len() && matches!(bytes[idx], b' ' | b'\t') {
            idx += 1;
        }
        if idx < bytes.len() && matches!(bytes[idx], b'"' | b'\'') {
            let quote = bytes[idx];
            result.push_str(&input[cursor..=idx]);
            idx += 1;
            while idx < bytes.len() {
                if bytes[idx] == b'\\' && idx + 1 < bytes.len() {
                    idx += 2;
                    continue;
                }
                if bytes[idx] == quote {
                    break;
                }
                idx += 1;
            }
            result.push_str(replacement);
            if idx < bytes.len() {
                result.push(char::from(quote));
                idx += 1;
            }
            cursor = idx;
            continue;
        }
        result.push_str(&input[cursor..idx]);
        while idx < bytes.len() && !matches!(bytes[idx], b'\n' | b'\r' | b',' | b';' | b'}' | b')')
        {
            idx += 1;
        }
        result.push_str(replacement);
        cursor = idx;
    }

    result
}

fn scrub_bearer_tokens(input: &str, replacement: &str) -> String {
    let mut result = String::with_capacity(input.len());
    let lower = input.to_ascii_lowercase();
    let bytes = input.as_bytes();
    let needle = "bearer ";
    let mut cursor = 0usize;

    while cursor < input.len() {
        let Some(rel_idx) = lower[cursor..].find(needle) else {
            result.push_str(&input[cursor..]);
            break;
        };
        let match_start = cursor + rel_idx;
        let boundary_before = match_start == 0
            || !(bytes[match_start - 1].is_ascii_alphanumeric()
                || matches!(bytes[match_start - 1], b'-' | b'_'));
        let val_start = match_start + needle.len();
        if !boundary_before || val_start >= bytes.len() {
            result.push_str(&input[cursor..val_start]);
            cursor = val_start;
            continue;
        }
        result.push_str(&input[cursor..val_start]);
        let mut val_end = val_start;
        while val_end < bytes.len()
            && !matches!(
                bytes[val_end],
                b' ' | b'\t' | b'\n' | b'\r' | b'"' | b'\'' | b',' | b';' | b'}' | b')' | b']'
            )
        {
            val_end += 1;
        }
        if val_end > val_start {
            result.push_str(replacement);
        }
        cursor = val_end;
    }

    result
}

fn scrub_query_param(input: &str, param_lower: &str, replacement: &str) -> String {
    let mut result = String::with_capacity(input.len());
    let lower = input.to_ascii_lowercase();
    let bytes = input.as_bytes();
    let key_len = param_lower.len();
    let mut cursor = 0usize;

    while cursor < input.len() {
        let Some(rel_idx) = lower[cursor..].find(param_lower) else {
            result.push_str(&input[cursor..]);
            break;
        };
        let match_start = cursor + rel_idx;
        let match_end = match_start + key_len;
        let preceded = match_start > 0 && matches!(bytes[match_start - 1], b'?' | b'&');
        let followed = match_end < bytes.len() && bytes[match_end] == b'=';
        if !preceded || !followed {
            result.push_str(&input[cursor..match_end]);
            cursor = match_end;
            continue;
        }
        let val_start = match_end + 1;
        result.push_str(&input[cursor..val_start]);
        let mut val_end = val_start;
        while val_end < bytes.len()
            && !matches!(
                bytes[val_end],
                b'&' | b'#' | b' ' | b'\t' | b'\n' | b'\r' | b'"' | b'\'' | b')' | b'>' | b']'
            )
        {
            val_end += 1;
        }
        result.push_str(replacement);
        cursor = val_end;
    }

    result
}
