//! Shared test support helpers and test doubles for `foundation_ui_native`.

#[cfg(all(
    feature = "android-device-host",
    any(target_os = "linux", target_os = "macos", target_os = "windows")
))]
pub(crate) mod android_device;
#[cfg(any(
    feature = "desktop",
    all(feature = "test-infrastructure", not(target_family = "wasm"))
))]
pub(crate) mod choose;
#[cfg(all(feature = "test-infrastructure", not(target_family = "wasm")))]
pub(crate) mod media_route;
pub(crate) mod png;
#[cfg(feature = "tasks")]
pub(crate) mod task_process;
