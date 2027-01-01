//! Verify `DescriptionList` behavior across live Web, Android, and iOS hosts.

#[cfg(feature = "android-acceptance")]
#[path = "android.rs"]
mod android;
#[cfg(all(feature = "ios-acceptance", target_os = "macos"))]
#[path = "ios.rs"]
mod ios;
#[path = "live_dsl.rs"]
mod live_dsl;
#[path = "live_protocol.rs"]
mod live_protocol;
#[path = "live_spec.rs"]
mod live_spec;
#[path = "web.rs"]
mod web;
