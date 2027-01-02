//! Key-value store migrations and backend bindings.

pub mod postgres;
pub mod sql_kv_store;
pub mod sqlite;

pub use postgres::migrations::MIGRATIONS as KV_POSTGRES_MIGRATIONS;
pub use sql_kv_store::SqlKvStore;
pub use sqlite::migrations::MIGRATIONS as KV_SQLITE_MIGRATIONS;
