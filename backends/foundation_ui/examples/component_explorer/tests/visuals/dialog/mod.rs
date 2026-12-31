//! Visual acceptance tests for the `Dialog` component.
//!
//! Each platform module and its reference assets live under
//! `tests/visuals/dialog/<platform>/`.

#[cfg(feature = "android-visuals")]
mod android;
#[cfg(feature = "desktop-visuals")]
mod desktop_gpui;
#[cfg(feature = "ios-visuals")]
mod ios;
#[cfg(feature = "web-visuals")]
mod web;
