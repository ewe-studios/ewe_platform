//! Bounded-memory streaming output redactor for secrets and high-entropy tokens.
//!
//! [`StreamingRedactor`] scrubs registered secret values even when they split
//! across arbitrary chunk boundaries, and scrubs high-entropy secret-like
//! tokens whose Shannon entropy meets or exceeds the configured threshold.

use zeroize::{Zeroize as _, Zeroizing};

/// Configuration for [`StreamingRedactor`].
#[derive(Debug, Clone, PartialEq)]
pub struct RedactorConfig {
    /// Maximum tail bytes retained across streaming chunk boundaries.
    ///
    /// Defaults to 256 bytes, bounding memory while covering long tokens and
    /// API keys split across chunks.
    pub max_overlap_bytes: usize,
    /// Minimum Shannon entropy in bits per byte required to classify an
    /// unregistered token as a secret.
    ///
    /// Defaults to 4.2 bits per byte, separating random base64/hex tokens from
    /// normal English identifiers and log text.
    pub entropy_threshold: f64,
    /// Minimum contiguous token length in bytes inspected by the high-entropy
    /// detector.
    ///
    /// Defaults to 24 bytes.
    pub min_token_len: usize,
    /// Marker string emitted in place of every redacted secret or token.
    ///
    /// Defaults to `"[REDACTED]"`.
    pub replacement: String,
}

impl Default for RedactorConfig {
    fn default() -> Self {
        Self {
            max_overlap_bytes: 256,
            entropy_threshold: 4.2,
            min_token_len: 24,
            replacement: "[REDACTED]".to_string(),
        }
    }
}

impl RedactorConfig {
    /// Override the maximum sliding overlap buffer size in bytes.
    #[must_use]
    pub fn with_max_overlap_bytes(mut self, bytes: usize) -> Self {
        self.max_overlap_bytes = bytes;
        self
    }

    /// Override the Shannon entropy threshold in bits per byte.
    #[must_use]
    pub fn with_entropy_threshold(mut self, threshold: f64) -> Self {
        self.entropy_threshold = threshold;
        self
    }

    /// Override the minimum token length for high-entropy detection.
    #[must_use]
    pub fn with_min_token_len(mut self, len: usize) -> Self {
        self.min_token_len = len;
        self
    }

    /// Override the replacement marker text.
    #[must_use]
    pub fn with_replacement(mut self, replacement: impl Into<String>) -> Self {
        self.replacement = replacement.into();
        self
    }
}

/// Stateful streaming byte redactor with bounded overlap memory.
pub struct StreamingRedactor {
    config: RedactorConfig,
    known_secrets: Vec<Zeroizing<Vec<u8>>>,
    pending: Vec<u8>,
}

impl core::fmt::Debug for StreamingRedactor {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("StreamingRedactor")
            .field("config", &self.config)
            .field("known_secrets_count", &self.known_secrets.len())
            .field("pending_len", &self.pending.len())
            .finish()
    }
}

impl Drop for StreamingRedactor {
    fn drop(&mut self) {
        self.pending.zeroize();
    }
}

impl StreamingRedactor {
    /// Create a streaming redactor with `config`.
    #[must_use]
    pub fn new(config: RedactorConfig) -> Self {
        Self {
            config,
            known_secrets: Vec::new(),
            pending: Vec::new(),
        }
    }

    /// Register a known secret value for exact-match streaming redaction.
    ///
    /// Empty slices are ignored. Known secrets stay ordered longest-first so
    /// longer matches win over shorter prefixes.
    pub fn register_secret(&mut self, secret: impl AsRef<[u8]>) {
        let bytes = secret.as_ref();
        if bytes.is_empty() {
            return;
        }
        if self
            .known_secrets
            .iter()
            .any(|existing| existing.as_slice() == bytes)
        {
            return;
        }
        self.known_secrets.push(Zeroizing::new(bytes.to_vec()));
        self.known_secrets
            .sort_by_key(|secret| std::cmp::Reverse(secret.len()));
    }

    /// Feed the next output chunk and return redacted bytes ready to emit.
    #[must_use]
    pub fn push_chunk(&mut self, chunk: &[u8]) -> Vec<u8> {
        self.pending.extend_from_slice(chunk);
        self.drain_ready(false)
    }

    /// Flush all buffered tail bytes at end-of-stream and clear internal buffers.
    #[must_use]
    pub fn finish(&mut self) -> Vec<u8> {
        let out = self.drain_ready(true);
        self.pending.zeroize();
        self.pending.clear();
        out
    }

    fn drain_ready(&mut self, is_final: bool) -> Vec<u8> {
        let replacement = self.config.replacement.as_bytes();
        let mut out = Vec::with_capacity(self.pending.len());
        let mut idx = 0;

        while idx < self.pending.len() {
            let remaining = &self.pending[idx..];

            if !is_final && self.has_incomplete_secret_prefix(remaining) {
                break;
            }

            if let Some(matched_len) = self.longest_complete_secret_match(remaining) {
                out.extend_from_slice(replacement);
                idx += matched_len;
                continue;
            }

            if is_token_byte(remaining[0]) {
                let mut run_len = 1;
                while run_len < remaining.len() && is_token_byte(remaining[run_len]) {
                    let sub = &remaining[run_len..];
                    if self.longest_complete_secret_match(sub).is_some()
                        || (!is_final && self.has_incomplete_secret_prefix(sub))
                    {
                        break;
                    }
                    run_len += 1;
                }
                // Include trailing base64 `=` padding bytes only when not followed by a token value.
                let mut eq_len = 0;
                while run_len + eq_len < remaining.len() && remaining[run_len + eq_len] == b'=' {
                    let sub = &remaining[run_len + eq_len..];
                    if self.longest_complete_secret_match(sub).is_some()
                        || (!is_final && self.has_incomplete_secret_prefix(sub))
                    {
                        break;
                    }
                    eq_len += 1;
                }
                let eq_at_end = run_len + eq_len == remaining.len();
                let followed_by_token = remaining
                    .get(run_len + eq_len)
                    .is_some_and(|&byte| is_token_byte(byte));
                if eq_len > 0 && !followed_by_token {
                    run_len += eq_len;
                }

                let reached_end = idx + run_len == self.pending.len() || (eq_len > 0 && eq_at_end);
                if !is_final && reached_end && run_len <= self.config.max_overlap_bytes {
                    break;
                }

                let token = &remaining[..run_len];
                if token.len() >= self.config.min_token_len
                    && shannon_entropy(token) >= self.config.entropy_threshold
                {
                    out.extend_from_slice(replacement);
                } else {
                    out.extend_from_slice(token);
                }
                idx += run_len;
                continue;
            }

            out.push(remaining[0]);
            idx += 1;
        }

        if idx > 0 {
            self.pending[..idx].zeroize();
            self.pending.drain(..idx);
        }
        out
    }

    fn has_incomplete_secret_prefix(&self, remaining: &[u8]) -> bool {
        if remaining.len() > self.config.max_overlap_bytes {
            return false;
        }
        self.known_secrets.iter().any(|secret| {
            let effective_len = secret.len().min(self.config.max_overlap_bytes);
            remaining.len() < effective_len && secret.starts_with(remaining)
        })
    }

    fn longest_complete_secret_match(&self, remaining: &[u8]) -> Option<usize> {
        self.known_secrets
            .iter()
            .find(|secret| remaining.starts_with(secret.as_slice()))
            .map(|secret| secret.len())
    }
}

fn is_token_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'/' | b'_' | b'-')
}

/// Compute Shannon entropy in bits per byte for `bytes`.
#[must_use]
pub fn shannon_entropy(bytes: &[u8]) -> f64 {
    if bytes.is_empty() {
        return 0.0;
    }
    let mut counts = [0u32; 256];
    for &byte in bytes {
        counts[usize::from(byte)] = counts[usize::from(byte)].saturating_add(1);
    }
    #[allow(clippy::cast_precision_loss)]
    let total = bytes.len() as f64;
    let mut entropy = 0.0;
    for count in counts {
        if count == 0 {
            continue;
        }
        let probability = f64::from(count) / total;
        entropy -= probability * probability.log2();
    }
    entropy
}
