//! Share component rules across hosts. Enable `components` for application view controls.
//! Enable `stories` for embedded story assets and component story definitions.
//! Enable `web` for the existing browser controls.
//! Enable `gpui-inspection` to inspect a desktop window.
//! Enable `inspection-driver` for the shared application inspection handler.

#![cfg_attr(
    not(any(
        feature = "stories",
        feature = "woff",
        all(
            any(
                feature = "gpui",
                feature = "gpui-inspection",
                feature = "inspection-driver"
            ),
            not(target_family = "wasm")
        )
    )),
    no_std
)]
#![allow(clippy::module_name_repetitions)]

extern crate alloc;

#[cfg(feature = "components")]
pub mod components;
#[cfg(feature = "font")]
pub mod font;
#[cfg(all(
    any(feature = "gpui", feature = "gpui-inspection"),
    any(target_os = "linux", target_os = "macos", target_os = "windows")
))]
pub mod gpui;
#[cfg(all(feature = "inspection-driver", not(target_family = "wasm")))]
pub mod inspection;
pub mod shared;
#[cfg(feature = "stories")]
pub mod stories;
pub mod theme;

#[cfg(feature = "web")]
pub mod web;

pub use theme::{components_css, web_css, COMPONENTS_CSS, NATIVE_THEME, NATIVE_THEME_JSON};
