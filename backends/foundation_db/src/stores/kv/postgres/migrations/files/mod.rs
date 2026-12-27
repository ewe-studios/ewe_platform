//! Embedded PostgreSQL migration files for the key-value store.

/// Migration 01: create the `kv_store` table.
pub const CREATE_KV_STORE_SQL: &str = include_str!("01-create-kv-store.sql");
