//! Visual acceptance tests for the `Checkbox` component.
//!
//! Each platform module keeps its reference images under
//! `tests/visuals/checkbox/<platform>/references/`.

#[cfg(feature = "android-visuals")]
mod android;
#[cfg(feature = "desktop-visuals")]
mod desktop_gpui;
#[cfg(feature = "ios-visuals")]
mod ios;
#[cfg(feature = "web-visuals")]
mod web;
