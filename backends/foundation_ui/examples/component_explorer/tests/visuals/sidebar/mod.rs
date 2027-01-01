//! Visual acceptance tests for the `Sidebar` component on Android and iOS.

#[cfg(feature = "android-visuals")]
mod android;
#[cfg(all(feature = "ios-visuals", target_os = "macos"))]
mod ios;
