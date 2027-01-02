//! Integration tests for `foundation_secrets`.

#![recursion_limit = "256"]

#[path = "secrets_suite/access_tests.rs"]
mod access_tests;
#[path = "secrets_suite/audit_tests.rs"]
mod audit_tests;
#[path = "secrets_suite/bag_tests.rs"]
mod bag_tests;
#[path = "secrets_suite/common.rs"]
mod common;
#[path = "secrets_suite/manifest_tests.rs"]
mod manifest_tests;
#[path = "secrets_suite/migration_tests.rs"]
mod migration_tests;
#[path = "secrets_suite/redactor_tests.rs"]
mod redactor_tests;
#[path = "secrets_suite/service_and_sealing_tests.rs"]
mod service_and_sealing_tests;
#[path = "secrets_suite/vault_tests.rs"]
mod vault_tests;
