//! Shared Gallery services and their host interfaces.

mod backend;
mod config;
mod domain;
mod error;
pub mod ports;
#[cfg(all(feature = "server", not(target_family = "wasm")))]
pub mod server;
pub mod storage;
#[cfg(feature = "surface")]
pub mod surface;
mod view;

pub use backend::GalleryBackendService;
pub use config::GalleryConfig;
pub use domain::*;
pub use error::GalleryError;
pub use view::GalleryViewService;

#[cfg(any(
    all(feature = "server", not(target_family = "wasm")),
    all(feature = "web", target_family = "wasm"),
))]
const TURSO_BROWSER_PATH: &str = "/turso/main.es.js";

#[cfg(all(target_family = "wasm", feature = "web"))]
mod web;
