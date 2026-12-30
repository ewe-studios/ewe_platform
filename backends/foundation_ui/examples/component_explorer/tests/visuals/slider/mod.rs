//! Visual acceptance tests for the `Slider` component.
//!
//! Platform modules and reference assets live under `tests/visuals/slider/<platform>/`.

#[cfg(feature = "android-visuals")]
mod android;
#[cfg(feature = "desktop-visuals")]
mod desktop_gpui;
#[cfg(feature = "ios-visuals")]
mod ios;
#[cfg(feature = "web-visuals")]
mod web;
