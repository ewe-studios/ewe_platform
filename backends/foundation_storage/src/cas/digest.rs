//! Canonical 32-byte BLAKE3 content digest and sharded storage key formatting.

use core::fmt;
use core::str::FromStr;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::cas::config::validate_key_prefix;
use crate::cas::CasError;

const DIGEST_PREFIX: &str = "blake3:";
const HEX_CHARS: &[u8; 16] = b"0123456789abcdef";

/// Immutable 32-byte BLAKE3 content digest.
///
/// Formats canonically as `"blake3:<64-lowercase-hex>"`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CasDigest([u8; 32]);

impl CasDigest {
    /// Creates a [`CasDigest`] from a 32-byte array.
    #[must_use]
    pub const fn from_bytes(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }

    /// Returns the raw 32-byte digest array.
    #[must_use]
    pub const fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }

    /// Encodes the raw 32 bytes as 64 lowercase hexadecimal characters.
    #[must_use]
    pub fn to_hex(&self) -> String {
        let mut out = String::with_capacity(64);
        for &byte in &self.0 {
            out.push(char::from(HEX_CHARS[usize::from(byte >> 4)]));
            out.push(char::from(HEX_CHARS[usize::from(byte & 0x0f)]));
        }
        out
    }

    /// Parses a canonical `"blake3:<64-hex>"` digest string.
    ///
    /// # Errors
    ///
    /// Returns [`CasError::InvalidDigest`] when the prefix, length, or hexadecimal digits are invalid.
    pub fn parse(raw: &str) -> Result<Self, CasError> {
        let Some(hex_part) = raw.strip_prefix(DIGEST_PREFIX) else {
            return Err(CasError::InvalidDigest {
                reason: "digest must start with 'blake3:'".to_string(),
            });
        };
        let bytes = hex_part.as_bytes();
        if bytes.len() != 64 {
            return Err(CasError::InvalidDigest {
                reason: format!("expected 64 hex characters, got {}", bytes.len()),
            });
        }
        let mut out = [0_u8; 32];
        let (pairs, _) = bytes.as_chunks::<2>();
        for (index, pair) in pairs.iter().enumerate() {
            let high = decode_hex_nibble(pair[0])?;
            let low = decode_hex_nibble(pair[1])?;
            out[index] = (high << 4) | low;
        }
        Ok(Self(out))
    }

    /// Formats the sharded storage key for a chunk blob.
    ///
    /// # Errors
    ///
    /// Returns [`CasError::InvalidConfig`] when `key_prefix` contains unsafe characters.
    pub fn blob_key(&self, key_prefix: &str) -> Result<String, CasError> {
        self.sharded_key(key_prefix, "blobs")
    }

    /// Formats the sharded storage key for a manifest object.
    ///
    /// # Errors
    ///
    /// Returns [`CasError::InvalidConfig`] when `key_prefix` contains unsafe characters.
    pub fn manifest_key(&self, key_prefix: &str) -> Result<String, CasError> {
        self.sharded_key(key_prefix, "manifests")
    }

    fn sharded_key(&self, key_prefix: &str, bucket: &str) -> Result<String, CasError> {
        let trimmed = validate_key_prefix(key_prefix)?;
        let hex = self.to_hex();
        let shard_a = &hex[0..2];
        let shard_b = &hex[2..4];
        if trimmed.is_empty() {
            Ok(format!("cas/v1/{bucket}/{shard_a}/{shard_b}/{hex}"))
        } else {
            Ok(format!(
                "{trimmed}/cas/v1/{bucket}/{shard_a}/{shard_b}/{hex}"
            ))
        }
    }
}

fn decode_hex_nibble(byte: u8) -> Result<u8, CasError> {
    match byte {
        b'0'..=b'9' => Ok(byte - b'0'),
        b'a'..=b'f' => Ok(byte - b'a' + 10),
        b'A'..=b'F' => Ok(byte - b'A' + 10),
        _ => Err(CasError::InvalidDigest {
            reason: format!("invalid hex byte: 0x{byte:02x}"),
        }),
    }
}

impl fmt::Display for CasDigest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{DIGEST_PREFIX}{}", self.to_hex())
    }
}

impl FromStr for CasDigest {
    type Err = CasError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s)
    }
}

impl Serialize for CasDigest {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}

impl<'de> Deserialize<'de> for CasDigest {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let raw = String::deserialize(deserializer)?;
        Self::parse(&raw).map_err(serde::de::Error::custom)
    }
}
