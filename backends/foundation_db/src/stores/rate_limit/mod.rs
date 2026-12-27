//! Rate-limit store migrations and backend bindings.

pub mod postgres;
pub mod sqlite;

pub use postgres::migrations::MIGRATIONS as RATE_LIMIT_POSTGRES_MIGRATIONS;
pub use sqlite::migrations::MIGRATIONS as RATE_LIMIT_SQLITE_MIGRATIONS;
