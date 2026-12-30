//! Unit test modules for `foundation_ui_native`.

#[allow(dead_code)]
#[path = "../support/mod.rs"]
mod support;

#[cfg(all(
    feature = "android-device-host",
    any(target_os = "linux", target_os = "macos", target_os = "windows")
))]
mod android;
#[cfg(all(
    feature = "desktop",
    any(target_os = "macos", target_os = "linux", target_os = "windows")
))]
mod desktop;
mod inspection;
#[cfg(all(
    feature = "test-infrastructure",
    feature = "tasks",
    target_os = "macos"
))]
mod ios_driver;
#[cfg(feature = "tasks")]
mod tasks;
#[cfg(all(feature = "visual-inspect", not(target_family = "wasm")))]
mod visuals;
