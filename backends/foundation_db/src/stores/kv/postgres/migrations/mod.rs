//! PostgreSQL migration set for the key-value store.

pub mod files;

use std::borrow::Cow;

use crate::core::schema::{Migration, MigrationSet, MigrationSource};

/// Migration group name for the PostgreSQL key-value store.
pub const GROUP_NAME: &str = "kv_postgres";

/// Ordered PostgreSQL migrations for the key-value store.
pub static MIGRATION_LIST: &[Migration] = &[Migration {
    id: "01_create_kv_store",
    name: "Create key-value store table",
    sql: files::CREATE_KV_STORE_SQL,
}];

/// Static [`MigrationSet`] for the PostgreSQL key-value store.
pub static MIGRATIONS: MigrationSet = MigrationSet {
    group: Cow::Borrowed(GROUP_NAME),
    source: MigrationSource::Static(MIGRATION_LIST),
};
