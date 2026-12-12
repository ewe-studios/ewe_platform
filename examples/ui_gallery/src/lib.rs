//! Shared Gallery services and their host interfaces.

mod backend;
mod config;
mod domain;
mod error;
pub mod ports;
pub mod storage;
mod view;

pub use backend::GalleryBackendService;
pub use config::GalleryConfig;
pub use domain::*;
pub use error::GalleryError;
pub use view::GalleryViewService;

#[cfg(all(target_family = "wasm", feature = "web"))]
#[path = "../web/bindings.rs"]
mod web;
