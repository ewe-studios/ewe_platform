//! PostgreSQL migration set for the authentication store.

pub mod files;

use std::borrow::Cow;

use crate::core::schema::{Migration, MigrationSet, MigrationSource};

/// Migration group name for the PostgreSQL authentication store.
pub const GROUP_NAME: &str = "auth_postgres";

/// Ordered PostgreSQL migrations for the authentication store.
pub static MIGRATION_LIST: &[Migration] = &[Migration {
    id: "01_setup_auth_tables",
    name: "Create authentication tables",
    sql: files::SETUP_AUTH_TABLES_SQL,
}];

/// Static [`MigrationSet`] for the PostgreSQL authentication store.
pub static MIGRATIONS: MigrationSet = MigrationSet {
    group: Cow::Borrowed(GROUP_NAME),
    source: MigrationSource::Static(MIGRATION_LIST),
};
