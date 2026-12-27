//! SQLite migration set for the document store.

pub mod files;

use std::borrow::Cow;

use crate::core::schema::{Migration, MigrationSet, MigrationSource};

/// Migration group name for the SQLite document store.
pub const GROUP_NAME: &str = "documents_sqlite";

/// Ordered SQLite migrations for the document store.
pub static MIGRATION_LIST: &[Migration] = &[
    Migration {
        id: "01_create_documents",
        name: "Create documents table for DocumentStore",
        sql: files::CREATE_DOCUMENTS_SQL,
    },
    Migration {
        id: "02_promote_document_columns",
        name: "Add promoted searchable columns to documents",
        sql: files::PROMOTE_DOCUMENT_COLUMNS_SQL,
    },
    Migration {
        id: "03_add_documents_r2_key",
        name: "Add r2_key column for R2 blob offload",
        sql: files::ADD_DOCUMENTS_R2_KEY_SQL,
    },
];

/// Static [`MigrationSet`] for the SQLite document store.
pub static MIGRATIONS: MigrationSet = MigrationSet {
    group: Cow::Borrowed(GROUP_NAME),
    source: MigrationSource::Static(MIGRATION_LIST),
};
