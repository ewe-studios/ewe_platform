//! SQLite migration set for durable promises and tasks.

use crate::core::schema::{embed_migrations, MigrationSet};

/// Migration group name for SQLite durable promises and tasks.
pub const GROUP_NAME: &str = "durable_promises_sqlite";

/// Embedded [`MigrationSet`] for SQLite durable promises and tasks.
pub static MIGRATIONS: MigrationSet =
    embed_migrations!("src/stores/durable_promises/sqlite/migrations/durable_promises_sqlite");

/// Returns the static SQLite durable promise [`MigrationSet`].
#[must_use]
pub const fn sqlite_promise_migrations() -> &'static MigrationSet {
    &MIGRATIONS
}
