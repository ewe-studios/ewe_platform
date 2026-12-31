//! Typed errors for Content-Addressable Storage (CAS) operations.

use core::error::Error;
use core::fmt;

use crate::cas::CasDigest;

/// Errors returned by CAS backends, pin stores, and the CAS engine.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CasError {
    /// The requested blob, manifest, or pin does not exist.
    NotFound { key: String },
    /// The computed BLAKE3 digest differs from the expected digest.
    DigestMismatch {
        expected: CasDigest,
        actual: CasDigest,
    },
    /// Digest text failed canonical parsing.
    InvalidDigest { reason: String },
    /// Manifest data, version, chunk offsets, or totals are invalid.
    InvalidManifest { reason: String },
    /// Configuration limits, strategy bounds, key prefix, or media type are invalid.
    InvalidConfig { reason: String },
    /// An active pin identifier already points to a different manifest digest.
    PinConflict { pin_id: String },
    /// An object, chunk, manifest, or chunk count exceeds configured limits.
    LimitExceeded { reason: String },
    /// The underlying blob backend or pin store returned an error.
    Backend { message: String },
}

impl fmt::Display for CasError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound { key } => write!(f, "cas object not found: {key}"),
            Self::DigestMismatch { expected, actual } => {
                write!(f, "cas digest mismatch: expected {expected}, got {actual}")
            }
            Self::InvalidDigest { reason } => write!(f, "invalid cas digest: {reason}"),
            Self::InvalidManifest { reason } => write!(f, "invalid cas manifest: {reason}"),
            Self::InvalidConfig { reason } => write!(f, "invalid cas config: {reason}"),
            Self::PinConflict { pin_id } => {
                write!(f, "cas pin conflict for pin identifier: {pin_id}")
            }
            Self::LimitExceeded { reason } => write!(f, "cas limit exceeded: {reason}"),
            Self::Backend { message } => write!(f, "cas backend error: {message}"),
        }
    }
}

impl Error for CasError {}
