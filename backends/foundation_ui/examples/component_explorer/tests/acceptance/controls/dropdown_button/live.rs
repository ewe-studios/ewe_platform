//! Verify `DropdownButton` behavior across live Web, Android, and iOS hosts.

#[cfg(feature = "android-acceptance")]
#[path = "android.rs"]
mod android;
#[path = "dsl.rs"]
mod dsl;
#[cfg(all(feature = "ios-acceptance", target_os = "macos"))]
#[path = "ios.rs"]
mod ios;
#[path = "protocol.rs"]
mod protocol;
#[path = "spec.rs"]
mod spec;
#[path = "web.rs"]
mod web;
