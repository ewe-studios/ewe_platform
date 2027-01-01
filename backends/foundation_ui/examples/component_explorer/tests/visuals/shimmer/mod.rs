//! Visual acceptance tests for the `Shimmer` component.
//!
//! Per-platform modules and assets live under `tests/visuals/shimmer/<platform>/`.

#[cfg(feature = "android-visuals")]
mod android;
#[cfg(feature = "desktop-visuals")]
mod desktop_gpui;
#[cfg(feature = "ios-visuals")]
mod ios;
#[cfg(feature = "web-visuals")]
mod web;
