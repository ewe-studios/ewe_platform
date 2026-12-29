//! Visual acceptance tests for the `Radio` component.
//!
//! Each platform module keeps its reference images under
//! `tests/visuals/radio/<platform>/references/`.

#[cfg(feature = "android-visuals")]
mod android;
#[cfg(feature = "desktop-visuals")]
mod desktop_gpui;
#[cfg(feature = "ios-visuals")]
mod ios;
#[cfg(feature = "web-visuals")]
mod web;
