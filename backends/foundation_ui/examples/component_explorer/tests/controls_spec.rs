//! Run the desktop component specifications with both delivery modes.

#![recursion_limit = "256"]
#![cfg(all(
    feature = "desktop-acceptance",
    any(target_os = "macos", target_os = "linux", target_os = "windows")
))]

#[path = "acceptance/controls/mod.rs"]
mod controls;
mod infra;
