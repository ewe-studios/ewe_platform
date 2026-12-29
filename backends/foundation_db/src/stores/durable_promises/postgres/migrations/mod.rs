//! PostgreSQL migration set for durable promises and tasks.

use crate::core::schema::{embed_migrations, MigrationSet};

/// Migration group name for PostgreSQL durable promises and tasks.
pub const GROUP_NAME: &str = "durable_promises_postgres";

/// Embedded [`MigrationSet`] for PostgreSQL durable promises and tasks.
pub static MIGRATIONS: MigrationSet =
    embed_migrations!("src/stores/durable_promises/postgres/migrations/durable_promises_postgres");

/// Returns the static PostgreSQL durable promise [`MigrationSet`].
#[must_use]
pub const fn postgres_promise_migrations() -> &'static MigrationSet {
    &MIGRATIONS
}
