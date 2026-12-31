//! Exercise the `EditorDiff` examples across live Web, Android, and iOS hosts.

#[cfg(feature = "android-acceptance")]
#[path = "android.rs"]
mod android;
#[cfg(all(feature = "ios-acceptance", target_os = "macos"))]
#[path = "ios.rs"]
mod ios;
#[path = "web.rs"]
mod web;
