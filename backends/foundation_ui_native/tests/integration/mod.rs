//! Integration test modules for `foundation_ui_native`.

#[allow(dead_code)]
#[path = "../support/mod.rs"]
mod support;

#[cfg(all(
    feature = "android-device-host",
    any(target_os = "linux", target_os = "macos", target_os = "windows")
))]
mod android_device;
#[cfg(all(feature = "test-infrastructure", not(target_family = "wasm")))]
mod browser;
mod core;
mod inspection_driver;
#[cfg(all(feature = "test-infrastructure", not(target_family = "wasm")))]
mod server;
#[cfg(feature = "storage")]
mod storage;
#[cfg(feature = "tasks")]
mod tasks;
