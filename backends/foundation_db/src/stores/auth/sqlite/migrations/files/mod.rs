//! Embedded SQLite migration files for the authentication store.

/// Migration 01: create the `users` table.
pub const CREATE_USERS_SQL: &str = include_str!("002_create_users.sql");

/// Migration 02: create the `sessions` table.
pub const CREATE_SESSIONS_SQL: &str = include_str!("003_create_sessions.sql");

/// Migration 03: create the `accounts` table.
pub const CREATE_ACCOUNTS_SQL: &str = include_str!("004_create_accounts.sql");

/// Migration 04: create the `verification_tokens` table.
pub const CREATE_VERIFICATION_TOKENS_SQL: &str = include_str!("005_create_verification_tokens.sql");

/// Migration 05: create the `oauth_credentials` table.
pub const CREATE_OAUTH_CREDENTIALS_SQL: &str = include_str!("006_create_oauth_credentials.sql");

/// Migration 06: create the `oauth_states` table.
pub const CREATE_OAUTH_STATES_SQL: &str = include_str!("007_create_oauth_states.sql");

/// Migration 07: create the `jwt_tokens` table.
pub const CREATE_JWT_TOKENS_SQL: &str = include_str!("008_create_jwt_tokens.sql");

/// Migration 08: create the `auth_states` table.
pub const CREATE_AUTH_STATES_SQL: &str = include_str!("009_create_auth_states.sql");

/// Migration 09: create the `api_keys` table.
pub const CREATE_API_KEYS_SQL: &str = include_str!("010_create_api_keys.sql");

/// Migration 10: create the `two_factor_secrets` and `two_factor_attempts` tables.
pub const CREATE_TWO_FACTOR_SQL: &str = include_str!("011_create_two_factor.sql");

/// Migration 11: create the `email_otps` table.
pub const CREATE_EMAIL_OTPS_SQL: &str = include_str!("012_create_email_otps.sql");

/// Migration 12: create the `magic_links` table.
pub const CREATE_MAGIC_LINKS_SQL: &str = include_str!("013_create_magic_links.sql");

/// Migration 13: create the `audit_logs` table.
pub const CREATE_AUDIT_LOGS_SQL: &str = include_str!("015_create_audit_logs.sql");

/// Migration 14: create the `oauth_clients` table.
pub const CREATE_OAUTH_CLIENTS_SQL: &str = include_str!("016_create_oauth_clients.sql");

/// Migration 15: create the `authorization_codes` table.
pub const CREATE_AUTHORIZATION_CODES_SQL: &str = include_str!("017_create_authorization_codes.sql");

/// Migration 16: create the `refresh_tokens` table.
pub const CREATE_REFRESH_TOKENS_SQL: &str = include_str!("018_create_refresh_tokens.sql");

/// Migration 17: create the `device_codes` table.
pub const CREATE_DEVICE_CODES_SQL: &str = include_str!("019_create_device_codes.sql");

/// Migration 18: create the `upstream_providers` table.
pub const CREATE_UPSTREAM_PROVIDERS_SQL: &str = include_str!("024_create_upstream_providers.sql");

/// Migration 19: create the `user_provider_links` table.
pub const CREATE_USER_PROVIDER_LINKS_SQL: &str = include_str!("025_create_user_provider_links.sql");

/// Migration 20: convert legacy authentication timestamps to Unix milliseconds.
pub const AUTH_TIMESTAMPS_MILLISECONDS_SQL: &str =
    include_str!("026_auth_timestamps_milliseconds.sql");

/// Migration 21: create the `tos_acceptances` table.
pub const CREATE_TOS_ACCEPTANCES_SQL: &str = include_str!("028_create_tos_acceptances.sql");
