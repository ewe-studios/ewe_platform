//! Verify `ColorPicker` behavior across live Web, Android, and iOS hosts.

#[cfg(feature = "android-acceptance")]
mod android;
#[cfg(all(feature = "ios-acceptance", target_os = "macos"))]
mod ios;
#[cfg(any(
    feature = "android-acceptance",
    all(feature = "ios-acceptance", target_os = "macos")
))]
mod live_dsl;
#[cfg(any(
    feature = "android-acceptance",
    all(feature = "ios-acceptance", target_os = "macos")
))]
mod live_protocol;
#[cfg(any(
    feature = "android-acceptance",
    all(feature = "ios-acceptance", target_os = "macos")
))]
mod live_spec;
mod web;
