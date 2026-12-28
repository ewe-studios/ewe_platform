//! Browser-driven integration tests.

#[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
mod choose_chrome;
mod latest_input;
