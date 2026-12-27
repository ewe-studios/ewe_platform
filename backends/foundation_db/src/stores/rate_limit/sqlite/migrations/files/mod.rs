//! Embedded SQLite migration files for the rate-limit store.

/// Migration 01: create the `rate_limits` table.
pub const CREATE_RATE_LIMITS_SQL: &str = include_str!("014_create_rate_limits.sql");

/// Migration 02: rebuild the `rate_limits` table with the documented shape.
pub const REBUILD_RATE_LIMITS_SQL: &str = include_str!("027_rebuild_rate_limits.sql");
