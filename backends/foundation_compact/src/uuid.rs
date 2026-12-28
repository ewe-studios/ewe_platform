//! Version four and version eight universally unique identifiers (UUIDs).
//!
//! Use [`UuidV4::from_entropy`] with the entropy source from the host context.
//! Use [`UuidV8::from_seed_bytes`] for deterministic custom identifiers.

use ::uuid::Builder;

pub use ::uuid::Uuid;

/// A version four UUID with the standard variant.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(try_from = "String", into = "String"))]
pub struct UuidV4(Uuid);

impl UuidV4 {
    /// Generate an identifier with the entropy source supplied by the caller.
    ///
    /// # Errors
    /// Returns the entropy source error.
    pub fn from_entropy<E>(fill: impl FnOnce(&mut [u8]) -> Result<(), E>) -> Result<Self, E> {
        let mut bytes = [0; 16];
        fill(&mut bytes)?;
        Ok(Self(Builder::from_random_bytes(bytes).into_uuid()))
    }

    /// The inner UUID value.
    #[must_use]
    pub fn into_uuid(self) -> Uuid {
        self.0
    }
}

impl core::str::FromStr for UuidV4 {
    type Err = &'static str;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let invalid = "Expected a version four UUID";
        let id = Uuid::try_parse(value).map_err(|_| invalid)?;
        if id.get_version_num() != 4 || id.get_variant() != ::uuid::Variant::RFC4122 {
            return Err(invalid);
        }
        Ok(Self(id))
    }
}

impl core::fmt::Display for UuidV4 {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        self.0.fmt(f)
    }
}

impl TryFrom<String> for UuidV4 {
    type Error = &'static str;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        value.parse()
    }
}

impl From<UuidV4> for String {
    fn from(value: UuidV4) -> Self {
        value.to_string()
    }
}

/// A version eight universally unique identifier (UUID) with the standard variant.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(try_from = "String", into = "String"))]
pub struct UuidV8(Uuid);

impl UuidV8 {
    /// Builds a deterministic version eight UUID from 16 seed bytes.
    ///
    /// Sets the Request for Comments (RFC) 9562 version eight bits and RFC 4122 variant bits.
    #[must_use]
    pub fn from_seed_bytes(bytes: [u8; 16]) -> Self {
        Self(Builder::from_custom_bytes(bytes).into_uuid())
    }

    /// Derives a deterministic version eight UUID from a BLAKE3 hash of `seed`.
    #[cfg(feature = "crypto-blake3")]
    #[must_use]
    pub fn from_blake3_seed(seed: &[u8]) -> Self {
        let digest = crate::crypto::Blake3Hasher::hash_bytes(seed);
        let mut bytes = [0u8; 16];
        bytes.copy_from_slice(&digest[..16]);
        Self::from_seed_bytes(bytes)
    }

    /// Consumes this identifier and returns the inner UUID value.
    #[must_use]
    pub fn into_uuid(self) -> Uuid {
        self.0
    }

    /// Borrows the inner UUID value.
    #[must_use]
    pub fn as_uuid(&self) -> &Uuid {
        &self.0
    }
}

impl core::str::FromStr for UuidV8 {
    type Err = &'static str;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let invalid = "Expected a version eight UUID";
        let id = Uuid::try_parse(value).map_err(|_| invalid)?;
        if id.get_version_num() != 8 || id.get_variant() != ::uuid::Variant::RFC4122 {
            return Err(invalid);
        }
        Ok(Self(id))
    }
}

impl core::fmt::Display for UuidV8 {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        self.0.fmt(f)
    }
}

impl TryFrom<String> for UuidV8 {
    type Error = &'static str;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        value.parse()
    }
}

impl From<UuidV8> for String {
    fn from(value: UuidV8) -> Self {
        value.to_string()
    }
}
