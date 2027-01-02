// Integration tests — organized by scenario.
mod auth_correctness;
mod auth_security;
mod body_streaming;
mod clock_injection;
mod e2e;
mod idp_server;
mod provider_admin;
mod provider_service;
mod sign_in_policy;
#[cfg(feature = "social-integration-tests")]
mod social_upstream;
mod tos_login_gate;
mod upstream_client;
mod vault;

use foundation_core::valtron::BlockingFutureExt;
use foundation_db::{StorageBackend, StorageProvider};

/// A migrated Turso-backed `StorageProvider`. Its constructor is async; test
/// setup is a sync boundary, so this waits for it with `.block()`.
pub(crate) fn turso_provider(url: String) -> StorageProvider {
    async move {
        StorageProvider::new(StorageBackend::Turso {
            url,
            ctx: foundation_context::Ctx::host().into(),
        })
        .await
    }
    .block()
    .expect("init turso")
}
