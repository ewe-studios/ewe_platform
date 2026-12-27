//! Embedded SQLite migration files for the document store.

/// Migration 01: create the `documents` table.
pub const CREATE_DOCUMENTS_SQL: &str = include_str!("020_create_documents.sql");

/// Migration 02: add promoted searchable columns to `documents`.
pub const PROMOTE_DOCUMENT_COLUMNS_SQL: &str = include_str!("021_promote_document_columns.sql");

/// Migration 03: add the `r2_key` column for object storage offload.
pub const ADD_DOCUMENTS_R2_KEY_SQL: &str = include_str!("022_add_documents_r2_key.sql");
