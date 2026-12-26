//! WOFF and WOFF2 container validation and decompression helpers.
//!
//! Pre-allocation table bounds checks run before `wuff` inflates any WOFF 1.0 table.

use alloc::vec::Vec;

use super::FontError;

/// Function signature for a WOFF/WOFF2 decoder callback.
pub type WoffDecodeFn = fn(&[u8], &WoffLimits) -> Result<Vec<u8>, FontError>;

/// Configurable limits for WOFF and WOFF2 decompression.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WoffLimits {
    max_table_bytes: u64,
}

impl WoffLimits {
    /// Default uncompressed table budget: 128 MiB, matching `wuff`'s WOFF2 ceiling.
    pub const DEFAULT_MAX_TABLE_BYTES: u64 = 128 * 1024 * 1024;

    /// Create limits with the default 128 MiB table ceiling.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            max_table_bytes: Self::DEFAULT_MAX_TABLE_BYTES,
        }
    }

    /// Set the maximum sum of uncompressed WOFF table sizes in bytes.
    #[must_use]
    pub const fn with_max_table_bytes(mut self, max_table_bytes: u64) -> Self {
        self.max_table_bytes = max_table_bytes;
        self
    }

    /// Return the configured uncompressed table byte ceiling.
    #[must_use]
    pub const fn max_table_bytes(&self) -> u64 {
        self.max_table_bytes
    }
}

impl Default for WoffLimits {
    fn default() -> Self {
        Self::new()
    }
}

/// Return `true` when `data` begins with a `wOFF` or `wOF2` header signature.
#[must_use]
pub fn is_woff(data: &[u8]) -> bool {
    matches!(data.get(..4), Some(b"wOFF" | b"wOF2"))
}

/// Return `true` when `url` has a `.woff` or `.woff2` path extension (ignoring query/fragment).
#[must_use]
pub fn names_woff(url: &str) -> bool {
    let path = url.split(['?', '#']).next().unwrap_or_default();
    path.rsplit_once('.').is_some_and(|(_, ext)| {
        ext.eq_ignore_ascii_case("woff") || ext.eq_ignore_ascii_case("woff2")
    })
}

/// Sum the declared uncompressed table lengths of a WOFF 1.0 directory.
///
/// Returns `Ok(None)` when the header or table directory is truncated so the downstream decoder
/// reports the format error.
///
/// # Errors
///
/// Returns [`FontError::InvalidWoffTableLength`] when any table declares `compLength > origLength`,
/// which prevents shared-block expansion attacks.
pub fn woff_tables_size(data: &[u8]) -> Result<Option<u64>, FontError> {
    let field = |at: usize| -> Option<u32> {
        let bytes: [u8; 4] = data.get(at..at + 4)?.try_into().ok()?;
        Some(u32::from_be_bytes(bytes))
    };
    let Some(tables) = data.get(12..14) else {
        return Ok(None);
    };
    let table_count = usize::from(u16::from_be_bytes([tables[0], tables[1]]));
    let mut total: u64 = 0;
    for table_index in 0..table_count {
        let Some(at) = table_index.checked_mul(20).and_then(|offset| 44usize.checked_add(offset))
        else {
            return Ok(None);
        };
        let (Some(compressed), Some(original)) = (field(at + 8), field(at + 12)) else {
            return Ok(None);
        };
        if compressed > original {
            return Err(FontError::InvalidWoffTableLength {
                table_index,
                compressed,
                original,
            });
        }
        total = total.saturating_add(u64::from(original));
    }
    Ok(Some(total))
}

/// Return the statically linked WOFF/WOFF2 decoder when `woff` is enabled without `woff-gate`.
#[must_use]
pub const fn linked_decoder() -> Option<WoffDecodeFn> {
    #[cfg(all(feature = "woff", not(feature = "woff-gate")))]
    {
        Some(decode_woff)
    }
    #[cfg(not(all(feature = "woff", not(feature = "woff-gate"))))]
    {
        None
    }
}

/// Decompress a WOFF or WOFF2 font into raw TrueType or OpenType bytes using `wuff`.
///
/// # Errors
///
/// Returns [`FontError`] when the header is not WOFF/WOFF2, when table bounds fail, or when
/// `wuff` rejects the payload.
#[cfg(feature = "woff")]
pub fn decode_woff(data: &[u8], limits: &WoffLimits) -> Result<Vec<u8>, FontError> {
    use alloc::format;

    let decoded = match data.get(..4) {
        Some(b"wOFF") => {
            if let Some(declared) = woff_tables_size(data)? {
                if declared > limits.max_table_bytes() {
                    return Err(FontError::WoffTableSizeLimitExceeded {
                        declared,
                        limit: limits.max_table_bytes(),
                    });
                }
            }
            wuff::decompress_woff1(data)
        }
        Some(b"wOF2") => wuff::decompress_woff2(data),
        _ => return Err(FontError::NotWoff),
    };
    decoded.map_err(|err| FontError::DecompressionFailed(format!("{err:?}")))
}
