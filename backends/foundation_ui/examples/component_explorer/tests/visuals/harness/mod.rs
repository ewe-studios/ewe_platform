//! Thin Component Explorer helpers for visual acceptance tests.
//!
//! All reusable visual comparison, cropping, threshold, and scan management APIs
//! live in `foundation_ui_native::inspect::visual`.

#[cfg(feature = "web-visuals")]
pub(crate) mod web;

#[cfg(any(
    feature = "web-visuals",
    feature = "android-visuals",
    feature = "ios-visuals",
    feature = "desktop-visuals"
))]
use std::path::{Path, PathBuf};

/// Return the root directory for Component Explorer visual acceptance tests.
#[cfg(any(
    feature = "web-visuals",
    feature = "android-visuals",
    feature = "ios-visuals",
    feature = "desktop-visuals"
))]
#[must_use]
pub(crate) fn visuals_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("visuals")
}
