/// Utility types for the IPC bus.
use std::ops::{Bound, RangeBounds};

use foundation_core::env::EntropySource;
use foundation_core::type_uuid::Bytes;
use serde::{Deserialize, Serialize};

use super::Error;

/// 4-byte alignment utility for wire format padding.
pub trait Align4 {
    /// Round up to the next multiple of 4.
    #[must_use]
    fn align4(self) -> Self;
}

impl Align4 for usize {
    #[inline]
    fn align4(mut self) -> Self {
        if (self & 0x3) != 0 {
            self = (self & !0x3) + 4;
        }
        self
    }
}

impl Align4 for u32 {
    #[inline]
    fn align4(mut self) -> Self {
        if (self & 0x3) != 0 {
            self = (self & !0x3) + 4;
        }
        self
    }
}

/// Unique identifier for each endpoint, assigned by the controller on connection.
#[derive(Debug, Copy, Clone, Eq, PartialEq, Serialize, Deserialize)]
pub struct EndpointID(Bytes);

impl EndpointID {
    /// Create a new random endpoint id from the injected entropy source.
    ///
    /// # Errors
    /// Returns [`Error::Entropy`] when the entropy source fails.
    pub fn new(entropy: &dyn EntropySource) -> Result<Self, Error> {
        let mut bytes = [0u8; 16];
        entropy
            .fill(&mut bytes)
            .map_err(|error| Error::Entropy(error.to_string()))?;
        Ok(Self(bytes))
    }
}

/// Convert a range to an `(offset, optional_size)` tuple.
#[must_use]
pub fn range_to_offset_size<S: RangeBounds<usize>>(bounds: S) -> (usize, Option<usize>) {
    let offset = match bounds.start_bound() {
        Bound::Included(&bound) => bound,
        Bound::Excluded(&bound) => bound + 1,
        Bound::Unbounded => 0,
    };
    let size = match bounds.end_bound() {
        Bound::Included(&bound) => Some(bound + 1 - offset),
        Bound::Excluded(&bound) => Some(bound - offset),
        Bound::Unbounded => None,
    };

    (offset, size)
}
