//! PostgreSQL migration set for the rate-limit store.

pub mod files;

use std::borrow::Cow;

use crate::core::schema::{Migration, MigrationSet, MigrationSource};

/// Migration group name for the PostgreSQL rate-limit store.
pub const GROUP_NAME: &str = "rate_limit_postgres";

/// Ordered PostgreSQL migrations for the rate-limit store.
pub static MIGRATION_LIST: &[Migration] = &[Migration {
    id: "01_create_rate_limits",
    name: "Create rate limits table",
    sql: files::CREATE_RATE_LIMITS_SQL,
}];

/// Static [`MigrationSet`] for the PostgreSQL rate-limit store.
pub static MIGRATIONS: MigrationSet = MigrationSet {
    group: Cow::Borrowed(GROUP_NAME),
    source: MigrationSource::Static(MIGRATION_LIST),
};
