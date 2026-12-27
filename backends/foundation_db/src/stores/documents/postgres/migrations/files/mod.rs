//! Embedded PostgreSQL migration files for the document store.

/// Migration 01: create the `documents` table with promoted columns and `r2_key`.
pub const CREATE_DOCUMENTS_SQL: &str = include_str!("01-create-documents.sql");
