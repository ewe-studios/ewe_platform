//! Share component rules across hosts. Enable `web` for browser controls.
//! Enable `gpui-inspection` to inspect a desktop window.

#![cfg_attr(
    not(all(
        feature = "gpui-inspection",
        any(target_os = "linux", target_os = "macos", target_os = "windows")
    )),
    no_std
)]
#![allow(clippy::module_name_repetitions)]

extern crate alloc;

#[cfg(all(
    feature = "gpui-inspection",
    any(target_os = "linux", target_os = "macos", target_os = "windows")
))]
pub mod gpui;
pub mod shared;

#[cfg(feature = "web")]
pub mod web;
