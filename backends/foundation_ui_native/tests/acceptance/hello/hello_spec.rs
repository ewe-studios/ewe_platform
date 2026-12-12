//! Open one Foundation view through each approved rendering host.
#![cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]

mod app;
mod dsl;
mod hello_android;
mod hello_desktop;
mod hello_ios;
mod hello_web;
mod hosts;
mod infra;
mod protocol;
mod shared;
mod spec;
