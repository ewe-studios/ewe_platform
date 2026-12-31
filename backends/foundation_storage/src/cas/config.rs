//! Configuration and limit validation for Content-Addressable Storage (CAS).

use crate::cas::{CasError, ChunkingStrategy};

/// Configuration limits, chunking strategy, verification, and grace period for CAS.
///
/// Every size cap, batch limit, and grace period lives on this struct so callers
/// can tune behavior without hard-coded limits in code paths.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CasConfig {
    /// Chunking strategy used for new writes.
    ///
    /// Defaults to `FastCdc { min_size: 16 KiB, avg_size: 64 KiB, max_size: 256 KiB }`,
    /// matching Borg and Restic content-defined chunking bounds.
    pub chunking: ChunkingStrategy,
    /// Enables BLAKE3 digest verification on manifest, chunk, and stream reads.
    ///
    /// Defaults to `true`.
    pub verify_on_read: bool,
    /// Minimum object age in milliseconds before Garbage Collection (GC) may delete it.
    ///
    /// Defaults to `3_600_000` (1 hour).
    pub gc_grace_period_ms: u64,
    /// Maximum byte length allowed for one chunk.
    ///
    /// Defaults to `8 * 1024 * 1024` (8 MiB, matching Amazon S3 multipart part sizing).
    pub max_chunk_bytes: usize,
    /// Maximum number of chunks allowed in one manifest.
    ///
    /// Defaults to `100_000`.
    pub max_manifest_chunks: u32,
    /// Maximum total logical byte length allowed for one stored object.
    ///
    /// Defaults to `10 * 1024 * 1024 * 1024` (10 GiB).
    pub max_object_bytes: u64,
    /// Maximum serialized manifest JSON byte length allowed on write and read.
    ///
    /// Defaults to `16 * 1024 * 1024` (16 MiB).
    pub max_manifest_bytes: usize,
    /// Maximum number of keys checked in one `head_many` batch.
    ///
    /// Defaults to `128`.
    pub head_batch_size: usize,
    /// Logical namespace prefix placed before `cas/v1/...` storage keys.
    ///
    /// Defaults to `""` (no prefix).
    pub key_prefix: String,
}

impl Default for CasConfig {
    fn default() -> Self {
        Self {
            chunking: ChunkingStrategy::FastCdc {
                min_size: 16 * 1024,
                avg_size: 64 * 1024,
                max_size: 256 * 1024,
            },
            verify_on_read: true,
            gc_grace_period_ms: 3_600_000,
            max_chunk_bytes: 8 * 1024 * 1024,
            max_manifest_chunks: 100_000,
            max_object_bytes: 10 * 1024 * 1024 * 1024,
            max_manifest_bytes: 16 * 1024 * 1024,
            head_batch_size: 128,
            key_prefix: String::new(),
        }
    }
}

impl CasConfig {
    /// Sets the chunking strategy.
    #[must_use]
    pub const fn with_chunking(mut self, chunking: ChunkingStrategy) -> Self {
        self.chunking = chunking;
        self
    }

    /// Sets whether reads verify BLAKE3 digests.
    #[must_use]
    pub const fn with_verify_on_read(mut self, verify_on_read: bool) -> Self {
        self.verify_on_read = verify_on_read;
        self
    }

    /// Sets the GC grace period in milliseconds.
    #[must_use]
    pub const fn with_gc_grace_period_ms(mut self, gc_grace_period_ms: u64) -> Self {
        self.gc_grace_period_ms = gc_grace_period_ms;
        self
    }

    /// Sets the maximum byte length allowed for one chunk.
    #[must_use]
    pub const fn with_max_chunk_bytes(mut self, max_chunk_bytes: usize) -> Self {
        self.max_chunk_bytes = max_chunk_bytes;
        self
    }

    /// Sets the maximum chunk count allowed in one manifest.
    #[must_use]
    pub const fn with_max_manifest_chunks(mut self, max_manifest_chunks: u32) -> Self {
        self.max_manifest_chunks = max_manifest_chunks;
        self
    }

    /// Sets the maximum total byte length allowed for one object.
    #[must_use]
    pub const fn with_max_object_bytes(mut self, max_object_bytes: u64) -> Self {
        self.max_object_bytes = max_object_bytes;
        self
    }

    /// Sets the maximum serialized manifest byte length.
    #[must_use]
    pub const fn with_max_manifest_bytes(mut self, max_manifest_bytes: usize) -> Self {
        self.max_manifest_bytes = max_manifest_bytes;
        self
    }

    /// Sets the maximum key count per `head_many` batch.
    #[must_use]
    pub const fn with_head_batch_size(mut self, head_batch_size: usize) -> Self {
        self.head_batch_size = head_batch_size;
        self
    }

    /// Sets the logical key prefix.
    #[must_use]
    pub fn with_key_prefix(mut self, key_prefix: impl Into<String>) -> Self {
        self.key_prefix = key_prefix.into();
        self
    }

    /// Validates all configuration bounds, chunking parameters, and the key prefix.
    ///
    /// # Errors
    ///
    /// Returns [`CasError::InvalidConfig`] when any bound or prefix is invalid.
    pub fn validate(&self) -> Result<(), CasError> {
        if self.max_chunk_bytes < 64 {
            return Err(CasError::InvalidConfig {
                reason: "max_chunk_bytes must be at least 64".to_string(),
            });
        }
        if self.max_manifest_chunks < 1 {
            return Err(CasError::InvalidConfig {
                reason: "max_manifest_chunks must be at least 1".to_string(),
            });
        }
        if self.max_manifest_bytes < 256 {
            return Err(CasError::InvalidConfig {
                reason: "max_manifest_bytes must be at least 256".to_string(),
            });
        }
        if self.head_batch_size < 1 {
            return Err(CasError::InvalidConfig {
                reason: "head_batch_size must be at least 1".to_string(),
            });
        }

        validate_key_prefix(&self.key_prefix)?;

        match self.chunking {
            ChunkingStrategy::Fixed { chunk_size } => {
                if chunk_size == 0 || chunk_size > self.max_chunk_bytes {
                    return Err(CasError::InvalidConfig {
                        reason: format!(
                            "fixed chunk_size {chunk_size} must be in 1..={}",
                            self.max_chunk_bytes
                        ),
                    });
                }
            }
            ChunkingStrategy::FastCdc {
                min_size,
                avg_size,
                max_size,
            } => {
                if min_size < 64
                    || min_size > avg_size
                    || avg_size > max_size
                    || max_size > self.max_chunk_bytes
                {
                    return Err(CasError::InvalidConfig {
                        reason: format!(
                            "fast_cdc bounds must satisfy 64 <= min({min_size}) <= avg({avg_size}) <= max({max_size}) <= max_chunk_bytes({})",
                            self.max_chunk_bytes
                        ),
                    });
                }
            }
        }

        Ok(())
    }

    /// Returns the storage prefix for chunk blobs under this configuration.
    ///
    /// # Errors
    ///
    /// Returns [`CasError::InvalidConfig`] when `key_prefix` is invalid.
    pub fn blobs_prefix(&self) -> Result<String, CasError> {
        let trimmed = validate_key_prefix(&self.key_prefix)?;
        if trimmed.is_empty() {
            Ok("cas/v1/blobs/".to_string())
        } else {
            Ok(format!("{trimmed}/cas/v1/blobs/"))
        }
    }

    /// Returns the storage prefix for manifests under this configuration.
    ///
    /// # Errors
    ///
    /// Returns [`CasError::InvalidConfig`] when `key_prefix` is invalid.
    pub fn manifests_prefix(&self) -> Result<String, CasError> {
        let trimmed = validate_key_prefix(&self.key_prefix)?;
        if trimmed.is_empty() {
            Ok("cas/v1/manifests/".to_string())
        } else {
            Ok(format!("{trimmed}/cas/v1/manifests/"))
        }
    }
}

/// Validates and trims leading and trailing `/` from a CAS key prefix.
///
/// # Errors
///
/// Returns [`CasError::InvalidConfig`] when the prefix contains `..`, `\`, or control characters.
pub fn validate_key_prefix(key_prefix: &str) -> Result<String, CasError> {
    if key_prefix.contains('\\') {
        return Err(CasError::InvalidConfig {
            reason: "key_prefix must not contain backslashes".to_string(),
        });
    }
    if key_prefix.chars().any(char::is_control) {
        return Err(CasError::InvalidConfig {
            reason: "key_prefix must not contain control characters".to_string(),
        });
    }
    let trimmed = key_prefix.trim_matches('/');
    if trimmed.split('/').any(|segment| segment == "..") {
        return Err(CasError::InvalidConfig {
            reason: "key_prefix must not contain '..' path traversal segments".to_string(),
        });
    }
    Ok(trimmed.to_string())
}
