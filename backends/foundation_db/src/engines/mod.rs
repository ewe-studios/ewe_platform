//! Low-level storage engine drivers.

#[cfg(all(not(target_arch = "wasm32"), feature = "r2"))]
pub mod cf_r2;

#[cfg(json_file_backend)]
pub mod json_file;

pub mod memory;

#[cfg(all(not(target_arch = "wasm32"), feature = "postgres"))]
pub mod postgres;

pub mod sqlite;

#[cfg(all(
    target_arch = "wasm32",
    any(
        feature = "wasm-bindgen-bindings",
        feature = "browser-storage",
        all(
            feature = "rusqlite-browser",
            target_os = "unknown",
            not(target_feature = "atomics")
        ),
        all(
            feature = "browser-turso",
            target_os = "unknown",
            not(target_feature = "atomics")
        )
    )
))]
pub use crate::wasm;
