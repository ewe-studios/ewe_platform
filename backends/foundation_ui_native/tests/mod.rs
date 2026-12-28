#[cfg(all(
    any(feature = "desktop", feature = "test-infrastructure"),
    any(target_os = "macos", target_os = "linux", target_os = "windows")
))]
#[path = "acceptance/choose/mod.rs"]
mod choose;
mod core_tests;
#[cfg(all(
    feature = "desktop",
    any(target_os = "macos", target_os = "linux", target_os = "windows")
))]
mod desktop_checkbox_tests;
#[cfg(all(
    feature = "desktop",
    feature = "desktop-headless-tests",
    any(target_os = "macos", target_os = "linux", target_os = "windows")
))]
mod desktop_control_alignment_tests;
#[cfg(all(
    feature = "desktop",
    any(target_os = "macos", target_os = "linux", target_os = "windows")
))]
mod desktop_native_picker_tests;
#[cfg(all(
    feature = "desktop",
    any(target_os = "macos", target_os = "linux", target_os = "windows")
))]
mod desktop_settings_forms_tests;
#[cfg(all(
    feature = "desktop",
    feature = "desktop-headless-tests",
    any(target_os = "macos", target_os = "linux", target_os = "windows")
))]
mod desktop_shell_motion_tests;
#[cfg(all(
    feature = "desktop",
    feature = "desktop-headless-tests",
    any(target_os = "macos", target_os = "linux", target_os = "windows")
))]
mod desktop_speech_tests;
#[cfg(all(
    feature = "desktop",
    any(target_os = "macos", target_os = "linux", target_os = "windows")
))]
mod desktop_system_notifications_tests;
#[cfg(all(
    feature = "desktop",
    any(feature = "visual-inspect", feature = "inspection-driver"),
    any(target_os = "macos", target_os = "linux", target_os = "windows")
))]
mod desktop_telemetry_tests;
#[cfg(all(
    feature = "desktop",
    any(target_os = "macos", target_os = "linux", target_os = "windows")
))]
mod desktop_text_system_tests;

#[cfg(feature = "tasks")]
mod tasks;

#[cfg(feature = "tasks")]
mod release_tasks;
mod resource_tests;

#[cfg(feature = "tasks")]
mod android_screen_tests;

#[cfg(feature = "tasks")]
mod ios_simulator_tests;

#[cfg(feature = "tasks")]
mod android_library;
#[cfg(feature = "tasks")]
mod resource_build;
#[cfg(feature = "storage")]
mod storage;

#[cfg(all(feature = "test-infrastructure", not(target_family = "wasm")))]
mod server_stub_tests;

#[cfg(all(
    feature = "test-infrastructure",
    any(target_os = "linux", target_os = "macos")
))]
mod desktop_observer_tests;

#[cfg(all(feature = "test-infrastructure", not(target_family = "wasm")))]
mod infra;
#[cfg(all(feature = "test-infrastructure", not(target_family = "wasm")))]
mod integration;

mod unit;
#[cfg(all(feature = "visual-inspect", not(target_family = "wasm")))]
mod visual_compare_tests;
