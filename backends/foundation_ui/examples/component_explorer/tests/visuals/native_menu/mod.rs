//! Visual acceptance tests for the `NativeMenu` component.
//!
//! Per-platform modules and assets live under `tests/visuals/native_menu/<platform>/`.

#[cfg(feature = "android-visuals")]
mod android;
#[cfg(feature = "desktop-visuals")]
mod desktop_gpui;
#[cfg(feature = "ios-visuals")]
mod ios;
#[cfg(feature = "web-visuals")]
mod web;
