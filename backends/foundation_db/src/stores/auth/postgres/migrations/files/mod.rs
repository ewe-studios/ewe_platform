//! Embedded PostgreSQL migration files for the authentication store.

/// Migration 01: create all authentication tables.
pub const SETUP_AUTH_TABLES_SQL: &str = include_str!("01-setup-auth-tables.sql");
