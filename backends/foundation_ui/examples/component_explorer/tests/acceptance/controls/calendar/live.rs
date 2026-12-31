//! Verify Calendar behavior across live Web, Android, and iOS host drivers.

#[cfg(feature = "android-acceptance")]
mod android;
#[allow(dead_code)]
#[path = "dsl.rs"]
mod dsl;
#[cfg(all(feature = "ios-acceptance", target_os = "macos"))]
mod ios;
#[allow(dead_code)]
#[path = "protocol.rs"]
mod protocol;
#[allow(dead_code)]
#[path = "spec.rs"]
mod spec;
#[cfg(feature = "server")]
#[path = "web.rs"]
mod web;
