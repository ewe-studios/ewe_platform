//! Verify `AlertDialog` live host behavior across Web, Android, and Apple iOS.

#[cfg(feature = "android-acceptance")]
mod android;
#[allow(dead_code)]
mod dsl;
#[cfg(all(feature = "ios-acceptance", target_os = "macos"))]
mod ios;
#[allow(dead_code)]
mod protocol;
#[allow(dead_code)]
mod spec;
#[cfg(feature = "server")]
mod web;
