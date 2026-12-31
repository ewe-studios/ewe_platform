//! Shared non-SQL helpers for Content-Addressable Storage (CAS) pin stores and blob adapters.

use std::collections::BTreeMap;

use foundation_storage::cas::{CasDigest, CasError, CasPin};

use crate::core::errors::StorageError;
use crate::core::storage_provider::SqlRow;

/// Maps a [`StorageError`] into [`CasError::Backend`].
#[allow(clippy::needless_pass_by_value)]
#[must_use]
pub fn map_storage_err(err: StorageError) -> CasError {
    CasError::Backend {
        message: err.to_string(),
    }
}

/// Validates that a CAS pin identifier is non-empty.
///
/// # Errors
///
/// Returns [`CasError::InvalidConfig`] when `pin_id` is empty.
pub fn validate_pin_id(pin_id: &str) -> Result<(), CasError> {
    if pin_id.is_empty() {
        return Err(CasError::InvalidConfig {
            reason: "pin_id must not be empty".to_string(),
        });
    }
    Ok(())
}

/// Converts a `u64` timestamp into a non-negative `i64` for SQL storage.
///
/// # Errors
///
/// Returns [`CasError::InvalidConfig`] when `value` exceeds `i64::MAX`.
pub fn u64_to_i64(value: u64) -> Result<i64, CasError> {
    i64::try_from(value).map_err(|_| CasError::InvalidConfig {
        reason: format!("created_at_ms {value} exceeds i64::MAX"),
    })
}

/// Converts a SQL `i64` timestamp into a `u64`.
///
/// # Errors
///
/// Returns [`CasError::Backend`] when `value` is negative.
pub fn i64_to_u64(value: i64) -> Result<u64, CasError> {
    u64::try_from(value).map_err(|_| CasError::Backend {
        message: format!("negative created_at_ms in cas_pins: {value}"),
    })
}

/// Serializes pin metadata as canonical JSON text.
///
/// # Errors
///
/// Returns [`CasError::Backend`] if serialization fails.
pub fn serialize_pin_metadata(metadata: &BTreeMap<String, String>) -> Result<String, CasError> {
    serde_json::to_string(metadata).map_err(|err| CasError::Backend {
        message: format!("failed to serialize pin metadata: {err}"),
    })
}

/// Decodes a `(pin_id, manifest_digest, created_at_ms, metadata)` row into a [`CasPin`].
///
/// # Errors
///
/// Returns [`CasError::Backend`] or [`CasError::InvalidDigest`] if any column is invalid.
pub fn decode_pin_row(row: &SqlRow) -> Result<CasPin, CasError> {
    let pin_id: String = row.get(0).map_err(map_storage_err)?;
    let digest_raw: String = row.get(1).map_err(map_storage_err)?;
    let created_raw: i64 = row.get(2).map_err(map_storage_err)?;
    let metadata_raw: String = row.get(3).map_err(map_storage_err)?;

    let manifest_digest = CasDigest::parse(&digest_raw)?;
    let created_at_ms = i64_to_u64(created_raw)?;
    let metadata: BTreeMap<String, String> =
        serde_json::from_str(&metadata_raw).map_err(|err| CasError::Backend {
            message: format!("failed to decode cas_pins metadata JSON: {err}"),
        })?;

    Ok(CasPin {
        pin_id,
        manifest_digest,
        created_at_ms,
        metadata,
    })
}

/// Decodes a single-column `manifest_digest` row.
///
/// # Errors
///
/// Returns [`CasError::Backend`] or [`CasError::InvalidDigest`] on invalid data.
pub fn decode_manifest_digest_row(row: &SqlRow) -> Result<CasDigest, CasError> {
    let digest_raw: String = row.get(0).map_err(map_storage_err)?;
    CasDigest::parse(&digest_raw)
}

/// Decodes a single-column integer existence flag row (`0` = false, non-zero = true).
///
/// # Errors
///
/// Returns [`CasError::Backend`] if the column is missing or has an unexpected type.
pub fn decode_exists_row(row: &SqlRow) -> Result<bool, CasError> {
    let flag: i64 = row.get(0).map_err(map_storage_err)?;
    Ok(flag != 0)
}
