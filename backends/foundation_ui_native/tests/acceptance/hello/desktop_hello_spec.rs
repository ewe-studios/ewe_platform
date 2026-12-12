//! Verify the two Hello scenarios that need a real desktop session.
#![cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
// The full suite uses additional methods on the shared scenario types.
#![allow(dead_code)]

mod app;
mod dsl;
mod hello_desktop;
mod hosts;
mod infra;
mod protocol;
mod shared;
mod spec;

pub(crate) use spec::valtron;

#[cfg(target_os = "linux")]
mod inspection_capabilities;
