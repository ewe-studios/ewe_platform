//! Embedded PostgreSQL migration files for the rate-limit store.

/// Migration 01: create the `rate_limits` table.
pub const CREATE_RATE_LIMITS_SQL: &str = include_str!("01-create-rate-limits.sql");
