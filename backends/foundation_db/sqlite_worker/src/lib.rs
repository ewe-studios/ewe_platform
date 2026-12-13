//! Build the SQLite worker separately so the browser loads the engine only in the worker.

#[cfg(target_arch = "wasm32")]
pub use foundation_db::wasm::SqliteWorker;
