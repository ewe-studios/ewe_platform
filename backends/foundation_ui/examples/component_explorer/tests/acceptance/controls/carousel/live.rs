//! Run the shared Carousel executable specification across live Web, Android, and iOS hosts.

#[cfg(feature = "android-acceptance")]
#[path = "android.rs"]
mod android;
#[allow(dead_code)]
#[path = "dsl.rs"]
mod dsl;
#[cfg(all(feature = "ios-acceptance", target_os = "macos"))]
#[path = "ios.rs"]
mod ios;
#[allow(dead_code)]
#[path = "protocol.rs"]
mod protocol;
#[allow(dead_code)]
#[path = "spec.rs"]
mod spec;
#[path = "web.rs"]
mod web;
