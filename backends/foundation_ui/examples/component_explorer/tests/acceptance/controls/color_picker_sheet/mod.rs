//! Verify `ColorPickerSheet` behavior across live Web, Android, and iOS hosts.

#[cfg(feature = "android-acceptance")]
mod android;
mod dsl;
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
mod protocol;
mod spec;
#[cfg(feature = "server")]
mod web;
