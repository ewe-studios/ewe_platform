//! Visual acceptance tests for the `Calendar` component.
//!
//! Co-located platform modules and audited reference assets live under
//! `tests/visuals/calendar/<platform>/`.

#[cfg(feature = "android-visuals")]
mod android;
#[cfg(feature = "desktop-visuals")]
mod desktop_gpui;
#[cfg(feature = "ios-visuals")]
mod ios;
#[cfg(feature = "web-visuals")]
mod web;
