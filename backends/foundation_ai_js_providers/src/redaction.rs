//! Secret, sensitive header, and query parameter redaction.
//!
//! The redactor removes raw, Uniform Resource Locator (URL)-encoded,
//! Base64-encoded, and JavaScript Object Notation (JSON)-escaped forms of
//! configured secrets plus sensitive headers and query parameters from errors,
//! diagnostic logs, and stream events.

use std::collections::{BTreeMap, BTreeSet};

use base64::Engine as _;

use crate::auth::AuthMode;
use crate::config::RedactionConfig;
use crate::error::StructuredError;
use crate::state::{StreamEvent, StreamEventPayload};

/// Multi-encoding secret, header, and query parameter redactor.
#[derive(Debug, Clone)]
pub struct SecretRedactor {
    config: RedactionConfig,
    /// Replacement patterns sorted longest-first to avoid partial leak remnants.
    patterns: Vec<String>,
}

impl SecretRedactor {
    /// Builds a redactor from configuration, optional authentication mode, and explicit environment map.
    #[must_use]
    pub fn new(
        config: RedactionConfig,
        auth_mode: Option<&AuthMode>,
        env_vars: &BTreeMap<String, String>,
    ) -> Self {
        let mut redactor = Self {
            config,
            patterns: Vec::new(),
        };
        if let Some(auth) = auth_mode {
            for secret in auth.collect_secrets() {
                redactor.add_secret(&secret);
            }
        }
        for value in env_vars.values() {
            redactor.add_secret(value);
        }
        redactor
    }

    /// Adds one secret and derives its raw, URL-encoded, Base64, and JSON-escaped variants.
    ///
    /// Values shorter than `min_secret_len` are ignored to preserve unrelated short text.
    pub fn add_secret(&mut self, secret: &str) {
        if secret.chars().count() < self.config.min_secret_len {
            return;
        }
        let mut candidates = BTreeSet::new();
        candidates.insert(secret.to_string());

        let url_upper = percent_encode_all_reserved(secret, true);
        let url_lower = percent_encode_all_reserved(secret, false);
        candidates.insert(url_upper.clone());
        candidates.insert(url_lower.clone());
        if secret.contains(' ') {
            candidates.insert(url_upper.replace("%20", "+"));
            candidates.insert(url_lower.replace("%20", "+"));
        }

        // Standard and URL-safe Base64 encodings (with and without padding).
        let b64_std = base64::engine::general_purpose::STANDARD.encode(secret.as_bytes());
        let b64_std_no_pad =
            base64::engine::general_purpose::STANDARD_NO_PAD.encode(secret.as_bytes());
        let b64_url = base64::engine::general_purpose::URL_SAFE.encode(secret.as_bytes());
        let b64_url_no_pad =
            base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(secret.as_bytes());
        candidates.insert(b64_std);
        candidates.insert(b64_std_no_pad);
        candidates.insert(b64_url);
        candidates.insert(b64_url_no_pad);

        // JSON-escaped string body (without surrounding quotes).
        if let Ok(json_quoted) = serde_json::to_string(secret) {
            if let Some(inner) = json_quoted
                .strip_prefix('"')
                .and_then(|s| s.strip_suffix('"'))
            {
                candidates.insert(inner.to_string());
            }
        }
        // Also match double-escaped JSON strings (for example inside nested logs).
        if let Ok(json_quoted) = serde_json::to_string(secret) {
            if let Ok(double_quoted) = serde_json::to_string(&json_quoted) {
                if let Some(inner) = double_quoted
                    .strip_prefix("\"\\\"")
                    .and_then(|s| s.strip_suffix("\\\"\""))
                {
                    candidates.insert(inner.to_string());
                }
            }
        }

        for candidate in candidates {
            if candidate.len() >= self.config.min_secret_len && !self.patterns.contains(&candidate)
            {
                self.patterns.push(candidate);
            }
        }
        // Sort longest-first so longer encoded forms replace before substrings.
        self.patterns
            .sort_by(|a, b| b.len().cmp(&a.len()).then_with(|| a.cmp(b)));
    }

    /// Returns `true` when the header name is classified as sensitive.
    #[must_use]
    pub fn is_sensitive_header(&self, name: &str) -> bool {
        let lower = name.trim().to_ascii_lowercase();
        self.config.sensitive_headers.contains(&lower)
    }

    /// Returns `true` when the query parameter name is classified as sensitive.
    #[must_use]
    pub fn is_sensitive_query_param(&self, name: &str) -> bool {
        let lower = name.trim().to_ascii_lowercase();
        self.config.sensitive_query_params.contains(&lower)
    }

    /// Redacts sensitive headers, query parameters, and encoded secret values from text.
    #[must_use]
    pub fn redact_str(&self, input: &str) -> String {
        let mut text = self.scrub_sensitive_headers(input);
        text = self.scrub_sensitive_query_params(&text);
        for pattern in &self.patterns {
            if text.contains(pattern.as_str()) {
                text = text.replace(pattern.as_str(), &self.config.replacement);
            }
        }
        text
    }

    /// Redacts secrets from a structured error message.
    #[must_use]
    pub fn redact_error(&self, mut error: StructuredError) -> StructuredError {
        error.message = self.redact_str(&error.message);
        error
    }

    /// Redacts secrets from stream event payload fields and metadata.
    #[must_use]
    pub fn redact_event(&self, mut event: StreamEvent) -> StreamEvent {
        event.payload = match event.payload {
            StreamEventPayload::TextChunk { text } => StreamEventPayload::TextChunk {
                text: self.redact_str(&text),
            },
            StreamEventPayload::ToolCall {
                id,
                name,
                arguments,
            } => StreamEventPayload::ToolCall {
                id: self.redact_str(&id),
                name: self.redact_str(&name),
                arguments: self.redact_str(&arguments),
            },
            StreamEventPayload::UsageUpdate {
                input_tokens,
                output_tokens,
                total_tokens,
            } => StreamEventPayload::UsageUpdate {
                input_tokens,
                output_tokens,
                total_tokens,
            },
            StreamEventPayload::Completion { stop_reason } => StreamEventPayload::Completion {
                stop_reason: self.redact_str(&stop_reason),
            },
        };

        let mut redacted_meta = BTreeMap::new();
        for (key, value) in event.metadata {
            let clean_val = if self.is_sensitive_header(&key) || self.is_sensitive_query_param(&key)
            {
                self.config.replacement.clone()
            } else {
                self.redact_str(&value)
            };
            redacted_meta.insert(key, clean_val);
        }
        event.metadata = redacted_meta;
        event
    }

    /// Redacts sensitive HTTP header values in a header list.
    #[must_use]
    pub fn redact_headers(&self, headers: &[(String, String)]) -> Vec<(String, String)> {
        headers
            .iter()
            .map(|(name, value)| {
                if self.is_sensitive_header(name) {
                    (name.clone(), self.config.replacement.clone())
                } else {
                    (name.clone(), self.redact_str(value))
                }
            })
            .collect()
    }

    fn scrub_sensitive_headers(&self, input: &str) -> String {
        let mut out = input.to_string();
        for header in &self.config.sensitive_headers {
            out = scrub_key_value_case_insensitive(&out, header, &self.config.replacement);
        }
        out
    }

    fn scrub_sensitive_query_params(&self, input: &str) -> String {
        let mut out = input.to_string();
        for param in &self.config.sensitive_query_params {
            out = scrub_query_param_case_insensitive(&out, param, &self.config.replacement);
        }
        out
    }
}

/// Percent-encodes every non-unreserved byte for URL-encoded secret matching.
fn percent_encode_all_reserved(input: &str, uppercase: bool) -> String {
    let mut encoded = String::with_capacity(input.len() * 3);
    for byte in input.as_bytes() {
        let is_unreserved =
            byte.is_ascii_alphanumeric() || matches!(*byte, b'-' | b'_' | b'.' | b'~');
        if is_unreserved {
            encoded.push(char::from(*byte));
        } else {
            let hi = byte >> 4;
            let lo = byte & 0x0f;
            encoded.push('%');
            encoded.push(hex_nibble(hi, uppercase));
            encoded.push(hex_nibble(lo, uppercase));
        }
    }
    encoded
}

fn hex_nibble(nibble: u8, uppercase: bool) -> char {
    match nibble {
        0..=9 => char::from(b'0' + nibble),
        10..=15 => {
            if uppercase {
                char::from(b'A' + (nibble - 10))
            } else {
                char::from(b'a' + (nibble - 10))
            }
        }
        _ => '0',
    }
}

/// Scrubs header-style `"header": "value"` and `Header: value` occurrences case-insensitively.
fn scrub_key_value_case_insensitive(input: &str, key_lower: &str, replacement: &str) -> String {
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

        // Require a word boundary before the header key.
        let boundary_before = match_start == 0 || !is_header_key_char(bytes[match_start - 1]);
        if !boundary_before {
            result.push_str(&input[cursor..match_end]);
            cursor = match_end;
            continue;
        }

        // Check for JSON-quoted key `"header": "value"` or plain `Header: value`.
        let mut idx = match_end;
        let json_key = idx < bytes.len() && bytes[idx] == b'"';
        if json_key {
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
        // Include separator and following spaces.
        idx += 1;
        while idx < bytes.len() && (bytes[idx] == b' ' || bytes[idx] == b'\t') {
            idx += 1;
        }

        if idx < bytes.len() && (bytes[idx] == b'"' || bytes[idx] == b'\'') {
            let quote = bytes[idx];
            result.push_str(&input[cursor..=idx]);
            idx += 1;
            // Advance to matching unescaped quote.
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

        // Plain header value extends to newline, comma, semicolon, closing brace, or end.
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

/// Scrubs URL query parameters matching `?param=value` or `&param=value` case-insensitively.
fn scrub_query_param_case_insensitive(input: &str, param_lower: &str, replacement: &str) -> String {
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

        let preceded_by_query_delim =
            match_start > 0 && matches!(bytes[match_start - 1], b'?' | b'&');
        let followed_by_eq = match_end < bytes.len() && bytes[match_end] == b'=';

        if !preceded_by_query_delim || !followed_by_eq {
            result.push_str(&input[cursor..match_end]);
            cursor = match_end;
            continue;
        }

        // Copy through `param=`.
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

fn is_header_key_char(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_'
}
