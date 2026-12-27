//! Embedded SQLite migration files for the key-value store.

/// Migration 01: create the `kv_store` table.
pub const CREATE_KV_STORE_SQL: &str = include_str!("001_create_kv_store.sql");
