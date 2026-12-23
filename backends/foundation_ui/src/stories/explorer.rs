//! Shared component explorer shell and story catalog entry point.
//!
//! Subsequent changes move the explorer shell and component story definitions
//! into this module.

use super::{EmbeddedDirectory, EXPLORER_MEDIA};

/// Return the embedded media directory used by the component explorer.
#[must_use]
pub const fn media() -> EmbeddedDirectory {
    EXPLORER_MEDIA
}
