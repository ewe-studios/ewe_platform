//! Share component rules across hosts. Enable `components` for application view controls.
//! Enable `stories` for embedded story assets and component story definitions.
//! Enable `web` for the existing browser controls.
//! Enable `gpui-inspection` to inspect a desktop window.

#![cfg_attr(
    not(any(
        feature = "stories",
        all(
            any(feature = "gpui", feature = "gpui-inspection"),
            any(target_os = "linux", target_os = "macos", target_os = "windows")
        )
    )),
    no_std
)]
#![allow(clippy::module_name_repetitions)]

extern crate alloc;

#[cfg(feature = "components")]
pub mod components;
#[cfg(all(
    any(feature = "gpui", feature = "gpui-inspection"),
    any(target_os = "linux", target_os = "macos", target_os = "windows")
))]
pub mod gpui;
pub mod shared;
#[cfg(feature = "stories")]
pub mod stories;

#[cfg(feature = "web")]
pub mod web;
