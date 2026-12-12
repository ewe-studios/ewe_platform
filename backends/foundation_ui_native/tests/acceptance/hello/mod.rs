//! Open one Foundation view through each approved rendering host.
#![cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]

mod android;
mod app;
mod desktop;
mod dsl;
mod hosts;
mod infra;
mod ios;
mod protocol;
mod shared;
mod spec;
mod web;
