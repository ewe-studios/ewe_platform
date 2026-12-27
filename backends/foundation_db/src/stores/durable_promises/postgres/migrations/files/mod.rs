//! Embedded PostgreSQL migration files for durable promises and tasks.

/// Migration 01: create the `durable_promises` and `durable_tasks` tables.
pub const SETUP_TABLES_SQL: &str = include_str!("01-setup-tables.sql");
