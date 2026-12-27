//! SQLite migration set for the authentication store.

pub mod files;

use std::borrow::Cow;

use crate::core::schema::{Migration, MigrationSet, MigrationSource};

/// Migration group name for the SQLite authentication store.
pub const GROUP_NAME: &str = "auth_sqlite";

/// Ordered SQLite migrations for the authentication store.
pub static MIGRATION_LIST: &[Migration] = &[
    Migration {
        id: "01_create_users",
        name: "Create users table",
        sql: files::CREATE_USERS_SQL,
    },
    Migration {
        id: "02_create_sessions",
        name: "Create sessions table",
        sql: files::CREATE_SESSIONS_SQL,
    },
    Migration {
        id: "03_create_accounts",
        name: "Create accounts table for OAuth",
        sql: files::CREATE_ACCOUNTS_SQL,
    },
    Migration {
        id: "04_create_verification_tokens",
        name: "Create verification tokens table",
        sql: files::CREATE_VERIFICATION_TOKENS_SQL,
    },
    Migration {
        id: "05_create_oauth_credentials",
        name: "Create OAuth credentials table",
        sql: files::CREATE_OAUTH_CREDENTIALS_SQL,
    },
    Migration {
        id: "06_create_oauth_states",
        name: "Create OAuth states table for PKCE",
        sql: files::CREATE_OAUTH_STATES_SQL,
    },
    Migration {
        id: "07_create_jwt_tokens",
        name: "Create JWT tokens table",
        sql: files::CREATE_JWT_TOKENS_SQL,
    },
    Migration {
        id: "08_create_auth_states",
        name: "Create auth states table",
        sql: files::CREATE_AUTH_STATES_SQL,
    },
    Migration {
        id: "09_create_api_keys",
        name: "Create API keys table",
        sql: files::CREATE_API_KEYS_SQL,
    },
    Migration {
        id: "10_create_two_factor",
        name: "Create two-factor authentication tables",
        sql: files::CREATE_TWO_FACTOR_SQL,
    },
    Migration {
        id: "11_create_email_otps",
        name: "Create email OTPs table",
        sql: files::CREATE_EMAIL_OTPS_SQL,
    },
    Migration {
        id: "12_create_magic_links",
        name: "Create magic links table",
        sql: files::CREATE_MAGIC_LINKS_SQL,
    },
    Migration {
        id: "13_create_audit_logs",
        name: "Create audit logs table",
        sql: files::CREATE_AUDIT_LOGS_SQL,
    },
    Migration {
        id: "14_create_oauth_clients",
        name: "Create OAuth clients table",
        sql: files::CREATE_OAUTH_CLIENTS_SQL,
    },
    Migration {
        id: "15_create_authorization_codes",
        name: "Create authorization codes table",
        sql: files::CREATE_AUTHORIZATION_CODES_SQL,
    },
    Migration {
        id: "16_create_refresh_tokens",
        name: "Create refresh tokens table",
        sql: files::CREATE_REFRESH_TOKENS_SQL,
    },
    Migration {
        id: "17_create_device_codes",
        name: "Create device codes table",
        sql: files::CREATE_DEVICE_CODES_SQL,
    },
    Migration {
        id: "18_create_upstream_providers",
        name: "Create upstream identity providers table for social login",
        sql: files::CREATE_UPSTREAM_PROVIDERS_SQL,
    },
    Migration {
        id: "19_create_user_provider_links",
        name: "Create user-provider links table for account linking",
        sql: files::CREATE_USER_PROVIDER_LINKS_SQL,
    },
    Migration {
        id: "20_auth_timestamps_milliseconds",
        name: "Convert legacy auth-table timestamps to Unix milliseconds",
        sql: files::AUTH_TIMESTAMPS_MILLISECONDS_SQL,
    },
    Migration {
        id: "21_create_tos_acceptances",
        name: "Create the Terms of Service acceptances table",
        sql: files::CREATE_TOS_ACCEPTANCES_SQL,
    },
];

/// Static [`MigrationSet`] for the SQLite authentication store.
pub static MIGRATIONS: MigrationSet = MigrationSet {
    group: Cow::Borrowed(GROUP_NAME),
    source: MigrationSource::Static(MIGRATION_LIST),
};
