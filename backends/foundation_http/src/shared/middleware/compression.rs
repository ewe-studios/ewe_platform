//! Streaming HTTP response compression middleware.
//!
//! Negotiates `Accept-Encoding` in [`HttpMiddleware::on_response_head`], skips
//! protocol upgrades (`101`), empty or already-encoded responses, and returns a
//! [`BodyTransform::Wrap`] with a streaming gzip, deflate, or brotli encoder.

use std::io::{self, Write};

use flate2::write::{DeflateEncoder, GzEncoder};
use flate2::Compression;
use foundation_netio::shared::http::SimpleMethod;

use crate::shared::context::Ctx;
use crate::shared::middleware::{
    append_vary_token, find_header_value, remove_header_ci, set_header_ci, BodyTransform,
    HttpMiddleware, RequestMeta, ResponseHead, StreamingBodyEncoder,
};

/// Supported HTTP compression algorithms.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompressionAlgorithm {
    /// Gzip compression (RFC 1952).
    Gzip,
    /// Brotli compression (RFC 7932, requires the `brotli` feature).
    Brotli,
    /// Deflate compression (RFC 1951).
    Deflate,
    /// Identity (no compression).
    Identity,
}

impl CompressionAlgorithm {
    /// Parse an `Accept-Encoding` token into a [`CompressionAlgorithm`].
    #[must_use]
    #[allow(
        clippy::should_implement_trait,
        reason = "a fallible lookup over four known values, not a total parser"
    )]
    pub fn from_str(s: &str) -> Option<Self> {
        match s.trim().to_lowercase().as_str() {
            "gzip" => Some(CompressionAlgorithm::Gzip),
            "br" => Some(CompressionAlgorithm::Brotli),
            "deflate" => Some(CompressionAlgorithm::Deflate),
            "identity" => Some(CompressionAlgorithm::Identity),
            _ => None,
        }
    }

    /// Return the wire `Content-Encoding` header token for this algorithm.
    #[must_use]
    pub fn content_encoding(self) -> &'static str {
        match self {
            CompressionAlgorithm::Gzip => "gzip",
            CompressionAlgorithm::Brotli => "br",
            CompressionAlgorithm::Deflate => "deflate",
            CompressionAlgorithm::Identity => "identity",
        }
    }

    /// Return `true` when this build includes an encoder for this algorithm.
    #[must_use]
    pub fn is_supported(self) -> bool {
        match self {
            CompressionAlgorithm::Gzip | CompressionAlgorithm::Deflate => true,
            CompressionAlgorithm::Brotli => cfg!(feature = "brotli"),
            CompressionAlgorithm::Identity => false,
        }
    }
}

/// Configuration for [`CompressionMiddleware`].
#[derive(Clone)]
pub struct CompressionConfig {
    /// Minimum declared response size to compress, in bytes.
    pub min_size: usize,
    /// Maximum declared response size to compress, in bytes.
    pub max_size: usize,
    /// Compression level (`1..=9` for gzip/deflate, `1..=11` for brotli).
    pub level: u32,
    /// Compressible media type prefixes.
    pub mime_types: Vec<String>,
    /// Preferred algorithm priority (first match wins on equal quality values).
    pub preferred_algorithms: Vec<CompressionAlgorithm>,
}

impl CompressionConfig {
    /// Create a compression configuration with defaults matching common web servers.
    #[must_use]
    pub fn new() -> Self {
        Self {
            min_size: 1024,
            max_size: 10_485_760,
            level: 6,
            mime_types: vec![
                "text/plain".to_string(),
                "text/html".to_string(),
                "text/css".to_string(),
                "text/javascript".to_string(),
                "application/javascript".to_string(),
                "application/json".to_string(),
                "application/xml".to_string(),
                "application/rss+xml".to_string(),
                "application/atom+xml".to_string(),
            ],
            preferred_algorithms: vec![
                CompressionAlgorithm::Brotli,
                CompressionAlgorithm::Gzip,
                CompressionAlgorithm::Deflate,
            ],
        }
    }

    /// Set the minimum declared response size to compress.
    #[must_use]
    pub fn with_min_size(mut self, size: usize) -> Self {
        self.min_size = size;
        self
    }

    /// Set the maximum declared response size to compress.
    #[must_use]
    pub fn with_max_size(mut self, size: usize) -> Self {
        self.max_size = size;
        self
    }

    /// Set the compression level.
    #[must_use]
    pub fn with_level(mut self, level: u32) -> Self {
        self.level = level;
        self
    }

    /// Add a compressible MIME type prefix.
    #[must_use]
    pub fn with_mime_type(mut self, mime: impl Into<String>) -> Self {
        self.mime_types.push(mime.into());
        self
    }

    /// Set preferred compression algorithms in priority order.
    #[must_use]
    pub fn with_algorithms(mut self, algorithms: Vec<CompressionAlgorithm>) -> Self {
        self.preferred_algorithms = algorithms;
        self
    }

    /// Return `true` when `content_type` matches a configured compressible MIME type.
    #[must_use]
    pub fn should_compress(&self, content_type: &str) -> bool {
        let media_type = content_type
            .split(';')
            .next()
            .unwrap_or(content_type)
            .trim()
            .to_ascii_lowercase();
        if media_type.is_empty() {
            return false;
        }
        self.mime_types.iter().any(|m| {
            let m_lower = m.to_ascii_lowercase();
            media_type == m_lower || media_type.starts_with(&m_lower)
        })
    }
}

impl Default for CompressionConfig {
    fn default() -> Self {
        Self::new()
    }
}

// ---------------------------------------------------------------------------
// Streaming encoders

/// Streaming gzip encoder backed by `flate2::write::GzEncoder`.
pub struct GzipStreamingEncoder {
    inner: GzEncoder<Vec<u8>>,
}

impl GzipStreamingEncoder {
    /// Create a new streaming gzip encoder at the given level (`0..=9`).
    #[must_use]
    pub fn new(level: u32) -> Self {
        Self {
            inner: GzEncoder::new(Vec::new(), Compression::new(level.min(9))),
        }
    }
}

impl StreamingBodyEncoder for GzipStreamingEncoder {
    fn encode(&mut self, chunk: &[u8]) -> io::Result<Vec<u8>> {
        if !chunk.is_empty() {
            self.inner.write_all(chunk)?;
            self.inner.flush()?;
        }
        Ok(std::mem::take(self.inner.get_mut()))
    }

    fn finish(self: Box<Self>) -> io::Result<Vec<u8>> {
        self.inner.finish()
    }
}

/// Streaming deflate encoder backed by `flate2::write::DeflateEncoder`.
pub struct DeflateStreamingEncoder {
    inner: DeflateEncoder<Vec<u8>>,
}

impl DeflateStreamingEncoder {
    /// Create a new streaming deflate encoder at the given level (`0..=9`).
    #[must_use]
    pub fn new(level: u32) -> Self {
        Self {
            inner: DeflateEncoder::new(Vec::new(), Compression::new(level.min(9))),
        }
    }
}

impl StreamingBodyEncoder for DeflateStreamingEncoder {
    fn encode(&mut self, chunk: &[u8]) -> io::Result<Vec<u8>> {
        if !chunk.is_empty() {
            self.inner.write_all(chunk)?;
            self.inner.flush()?;
        }
        Ok(std::mem::take(self.inner.get_mut()))
    }

    fn finish(self: Box<Self>) -> io::Result<Vec<u8>> {
        self.inner.finish()
    }
}

/// Streaming brotli encoder backed by `brotli::CompressorWriter`.
#[cfg(feature = "brotli")]
pub struct BrotliStreamingEncoder {
    inner: brotli::CompressorWriter<Vec<u8>>,
}

#[cfg(feature = "brotli")]
impl BrotliStreamingEncoder {
    /// Create a new streaming brotli encoder at the given quality level (`0..=11`).
    #[must_use]
    pub fn new(level: u32) -> Self {
        Self {
            inner: brotli::CompressorWriter::new(Vec::new(), 4096, level.min(11), 22),
        }
    }
}

#[cfg(feature = "brotli")]
impl StreamingBodyEncoder for BrotliStreamingEncoder {
    fn encode(&mut self, chunk: &[u8]) -> io::Result<Vec<u8>> {
        if !chunk.is_empty() {
            self.inner.write_all(chunk)?;
            self.inner.flush()?;
        }
        Ok(std::mem::take(self.inner.get_mut()))
    }

    fn finish(self: Box<Self>) -> io::Result<Vec<u8>> {
        Ok(self.inner.into_inner())
    }
}

// ---------------------------------------------------------------------------
// CompressionMiddleware

/// Streaming HTTP response compression middleware.
pub struct CompressionMiddleware {
    config: CompressionConfig,
}

impl CompressionMiddleware {
    /// Create a new compression middleware with the given configuration.
    #[must_use]
    pub fn new(config: CompressionConfig) -> Self {
        Self { config }
    }

    /// Create a compression middleware with default configuration.
    #[must_use]
    pub fn defaults() -> Self {
        Self::new(CompressionConfig::default())
    }

    /// Parse an `Accept-Encoding` header and select the highest-priority algorithm.
    #[must_use]
    pub fn select_algorithm(&self, accept_encoding: &str) -> Option<CompressionAlgorithm> {
        self.select_algorithm_filtered(accept_encoding, false)
    }

    fn select_supported_algorithm(&self, accept_encoding: &str) -> Option<CompressionAlgorithm> {
        self.select_algorithm_filtered(accept_encoding, true)
    }

    fn select_algorithm_filtered(
        &self,
        accept_encoding: &str,
        require_supported: bool,
    ) -> Option<CompressionAlgorithm> {
        let mut candidates: Vec<(CompressionAlgorithm, f32)> = Vec::new();

        for part in accept_encoding.split(',') {
            let part = part.trim();
            if part.is_empty() {
                continue;
            }

            let mut qvalue = 1.0f32;
            let encoding = if let Some(idx) = part.find(";q=") {
                let enc = part[..idx].trim();
                if let Ok(q) = part[idx + 3..].trim().parse::<f32>() {
                    qvalue = q;
                }
                enc
            } else {
                part
            };

            if encoding.eq_ignore_ascii_case("identity") && qvalue == 0.0 {
                return None;
            }

            if encoding == "*" || qvalue <= 0.0 {
                continue;
            }

            if let Some(alg) = CompressionAlgorithm::from_str(encoding) {
                if require_supported && !alg.is_supported() {
                    continue;
                }
                candidates.push((alg, qvalue));
            }
        }

        candidates.sort_by(|a, b| {
            let q_cmp = b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal);
            if q_cmp != std::cmp::Ordering::Equal {
                return q_cmp;
            }
            let a_idx = self
                .config
                .preferred_algorithms
                .iter()
                .position(|p| p == &a.0);
            let b_idx = self
                .config
                .preferred_algorithms
                .iter()
                .position(|p| p == &b.0);
            a_idx.cmp(&b_idx)
        });

        candidates.into_iter().map(|(alg, _)| alg).next()
    }

    fn build_encoder(
        &self,
        algorithm: CompressionAlgorithm,
    ) -> Option<Box<dyn StreamingBodyEncoder + Send>> {
        match algorithm {
            CompressionAlgorithm::Gzip => Some(Box::new(GzipStreamingEncoder::new(self.config.level))),
            CompressionAlgorithm::Deflate => {
                Some(Box::new(DeflateStreamingEncoder::new(self.config.level)))
            }
            #[cfg(feature = "brotli")]
            CompressionAlgorithm::Brotli => {
                Some(Box::new(BrotliStreamingEncoder::new(self.config.level)))
            }
            #[cfg(not(feature = "brotli"))]
            CompressionAlgorithm::Brotli => None,
            CompressionAlgorithm::Identity => None,
        }
    }
}

impl Default for CompressionMiddleware {
    fn default() -> Self {
        Self::new(CompressionConfig::default())
    }
}

impl HttpMiddleware for CompressionMiddleware {
    fn on_response_head(
        &self,
        _ctx: &Ctx,
        req: &RequestMeta,
        head: &mut ResponseHead,
    ) -> BodyTransform {
        // Never compress HEAD requests, 1xx/101 upgrades, 204 No Content, or 304 Not Modified.
        let status_code = head.status.clone().into_usize();
        if matches!(req.method, SimpleMethod::HEAD)
            || status_code < 200
            || status_code == 204
            || status_code == 304
        {
            return BodyTransform::Passthrough;
        }

        // Skip if already encoded.
        if find_header_value(&head.headers, "content-encoding").is_some() {
            return BodyTransform::Passthrough;
        }

        // Skip if content-type is absent or not compressible.
        let Some(content_type) = find_header_value(&head.headers, "content-type") else {
            return BodyTransform::Passthrough;
        };
        if !self.config.should_compress(&content_type) {
            return BodyTransform::Passthrough;
        }

        // Respect declared min_size / max_size when Content-Length is known.
        if let Some(len_str) = find_header_value(&head.headers, "content-length") {
            if let Ok(len) = len_str.trim().parse::<usize>() {
                if len < self.config.min_size || len > self.config.max_size {
                    return BodyTransform::Passthrough;
                }
            }
        }

        let Some(accept_encoding) = req.accept_encoding.as_deref() else {
            return BodyTransform::Passthrough;
        };
        let Some(algorithm) = self.select_supported_algorithm(accept_encoding) else {
            return BodyTransform::Passthrough;
        };
        let Some(encoder) = self.build_encoder(algorithm) else {
            return BodyTransform::Passthrough;
        };

        set_header_ci(
            &mut head.headers,
            "Content-Encoding",
            algorithm.content_encoding().to_string(),
        );
        append_vary_token(&mut head.headers, "Accept-Encoding");
        remove_header_ci(&mut head.headers, "content-length");

        BodyTransform::Wrap(encoder)
    }
}
