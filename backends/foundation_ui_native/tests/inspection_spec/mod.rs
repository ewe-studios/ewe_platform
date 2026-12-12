//! Executable specifications for native window measurements.

#![cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]

mod linux;
mod window;
