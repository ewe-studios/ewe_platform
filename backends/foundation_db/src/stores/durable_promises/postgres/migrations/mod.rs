//! PostgreSQL migration set for durable promises and tasks.

pub mod files;

use std::borrow::Cow;

use crate::core::schema::{Migration, MigrationSet, MigrationSource};

/// Migration group name for PostgreSQL durable promises and tasks.
pub const GROUP_NAME: &str = "durable_promises_postgres";

/// Ordered PostgreSQL migrations for durable promises and tasks.
pub static MIGRATION_LIST: &[Migration] = &[Migration {
    id: "01_setup_tables",
    name: "Create durable promises and tasks tables",
    sql: files::SETUP_TABLES_SQL,
}];

/// Static [`MigrationSet`] for PostgreSQL durable promises and tasks.
pub static MIGRATIONS: MigrationSet = MigrationSet {
    group: Cow::Borrowed(GROUP_NAME),
    source: MigrationSource::Static(MIGRATION_LIST),
};
