//! One driver for each approved Hello host.

#[cfg(all(
    any(target_os = "macos", target_os = "linux", target_os = "windows"),
    feature = "tasks"
))]
pub mod android;
#[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
pub mod desktop;
#[cfg(target_os = "macos")]
pub mod ios;
pub mod server;
#[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
pub mod web;
