//! Verify the two Hello scenarios that need a real desktop session.
#![cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
// The full suite uses additional methods on the shared scenario types.
#![allow(dead_code)]

include!("hello_tests.rs");

#[cfg(target_os = "linux")]
mod inspection_capabilities;

desktop_hello_tests!(desktop, DesktopHelloFixture);
server_hello_tests!(desktop_example, CombinedDesktopFixture);
