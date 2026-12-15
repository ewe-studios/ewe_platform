//! Run the desktop component specifications with both delivery modes.

#[path = "acceptance/controls/mod.rs"]
mod controls;
#[cfg(all(
    feature = "desktop-acceptance",
    any(target_os = "macos", target_os = "linux", target_os = "windows")
))]
mod infra;
