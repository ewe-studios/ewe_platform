//! Key-value store migrations and backend bindings.

pub mod postgres;
pub mod sqlite;

pub use postgres::migrations::MIGRATIONS as KV_POSTGRES_MIGRATIONS;
pub use sqlite::migrations::MIGRATIONS as KV_SQLITE_MIGRATIONS;
