//! PostgreSQL migration set for the document store.

pub mod files;

use std::borrow::Cow;

use crate::core::schema::{Migration, MigrationSet, MigrationSource};

/// Migration group name for the PostgreSQL document store.
pub const GROUP_NAME: &str = "documents_postgres";

/// Ordered PostgreSQL migrations for the document store.
pub static MIGRATION_LIST: &[Migration] = &[Migration {
    id: "01_create_documents",
    name: "Create documents table for DocumentStore",
    sql: files::CREATE_DOCUMENTS_SQL,
}];

/// Static [`MigrationSet`] for the PostgreSQL document store.
pub static MIGRATIONS: MigrationSet = MigrationSet {
    group: Cow::Borrowed(GROUP_NAME),
    source: MigrationSource::Static(MIGRATION_LIST),
};
