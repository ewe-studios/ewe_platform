//! Visual acceptance tests for the `Chart` component.
//!
//! Per-platform modules and assets live under `tests/visuals/chart/<platform>/`.

#[cfg(feature = "android-visuals")]
mod android;
#[cfg(feature = "desktop-visuals")]
mod desktop_gpui;
#[cfg(feature = "ios-visuals")]
mod ios;
#[cfg(feature = "server")]
mod web;
