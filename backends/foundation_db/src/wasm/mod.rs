//! Browser and Cloudflare storage bindings.

#[cfg(feature = "browser-storage")]
pub mod browser;

#[cfg(all(
    feature = "browser-turso",
    target_os = "unknown",
    not(target_feature = "atomics")
))]
pub mod browser_turso;

#[cfg(feature = "wasm-bindgen-bindings")]
pub mod bindgen;

#[cfg(feature = "wasm-bindgen-bindings")]
pub use bindgen::*;

#[cfg(any(feature = "wasm-bindgen-storage", feature = "do-sql"))]
pub mod wasm_storage;

#[cfg(feature = "wasm-bindgen-storage")]
pub use wasm_storage::*;

/// A Durable Object (DO) SQLite executor for the Durable Streams SQL VFS.
#[cfg(feature = "do-sql")]
pub use wasm_storage::DoSqlExecutor;

/// workers-rs interop: `From<worker::D1Database>` for `D1Database`.
#[cfg(feature = "workers-rs")]
pub mod workers_rs;

#[cfg(all(
    feature = "rusqlite-browser",
    target_os = "unknown",
    not(target_feature = "atomics")
))]
mod rusqlite;

#[cfg(all(
    feature = "rusqlite-browser",
    target_os = "unknown",
    not(target_feature = "atomics")
))]
mod worker_owner;

#[cfg(all(
    feature = "rusqlite-browser",
    target_os = "unknown",
    not(target_feature = "atomics")
))]
pub use rusqlite::RusqliteStore;

#[cfg(all(
    feature = "rusqlite-worker",
    target_os = "unknown",
    not(target_feature = "atomics")
))]
pub use rusqlite::worker::SqliteWorker;
