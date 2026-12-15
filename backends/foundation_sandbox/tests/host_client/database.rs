//! The database host stores satisfy the shared host storage contract.

use std::sync::Arc;

use foundation_context::Ctx;
use foundation_db::SqliteDoSql;
use foundation_sandbox::host_client::{
    DatabaseHostCredentials, DatabaseHostRegistry, HostCredentialStore, HostCredentials,
    HostRegistry,
};
use foundation_sandbox::shared::limits::SandboxLimits;
use foundation_sandbox::shared::Secret;

#[test]
fn the_database_stores_match_the_shared_contract() {
    crate::pool::block_on(async {
        let ctx = Ctx::host();
        let limits = SandboxLimits::default();
        let sql = Arc::new(
            SqliteDoSql::in_memory(ctx.clone())
                .await
                .expect("open the in-memory database"),
        );
        let registry = DatabaseHostRegistry::open(sql.clone())
            .await
            .expect("open the host registry");
        let credentials = DatabaseHostCredentials::open(sql.clone(), &limits)
            .await
            .expect("open the credential store");
        super::contract::host_contract(&ctx, &registry, &credentials).await;

        let saved = credentials
            .insert(&ctx, &Secret::new("persisted-secret"))
            .await
            .expect("save a credential");
        let reopened_registry = DatabaseHostRegistry::open(sql.clone())
            .await
            .expect("reopen the host registry");
        assert_eq!(
            reopened_registry
                .hosts()
                .await
                .expect("read the reopened hosts")
                .len(),
            registry.hosts().await.expect("read the hosts").len()
        );
        let reopened_credentials = DatabaseHostCredentials::open(sql, &limits)
            .await
            .expect("reopen the credential store");
        assert_eq!(
            reopened_credentials
                .read(&saved)
                .await
                .expect("read the saved credential")
                .expose(),
            "persisted-secret"
        );
    });
}
