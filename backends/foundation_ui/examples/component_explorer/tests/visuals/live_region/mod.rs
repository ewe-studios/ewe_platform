//! Visual acceptance tests for the `LiveRegion` component.
//!
//! Per-platform modules and assets live under `tests/visuals/live_region/<platform>/`.

#[cfg(feature = "android-visuals")]
mod android;
#[cfg(feature = "desktop-visuals")]
mod desktop_gpui;
#[cfg(feature = "ios-visuals")]
mod ios;
#[cfg(feature = "web-visuals")]
mod web;
