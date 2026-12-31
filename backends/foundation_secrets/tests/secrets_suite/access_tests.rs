//! Vault-scoped `All` vs `Selected` token access and empty-allowlist revocation tests.

#![cfg(not(target_arch = "wasm32"))]

use std::collections::BTreeSet;
use std::sync::Arc;

use foundation_secrets::{
    mint_token, on_scope_deleted_with_audit, remove_scope_with_audit, AuditReaderRole,
    AuditStreamConfig, MemoryAuditStream, MemoryTokenPolicyStore, ScopeAccess, SecretAuditStream,
    SecretsError, SqlAuditStream, SqlTokenPolicyStore, TokenPolicyConfig, TokenPolicyStore,
    VaultName, EMPTY_ALLOWLIST_REVOKED_REASON,
};

use crate::common::{test_ctx, test_turso_store};

#[allow(clippy::too_many_lines)]
async fn exercise_access_policies<P: TokenPolicyStore, A: SecretAuditStream>(
    policy: Arc<P>,
    audit: Arc<A>,
) {
    let (ctx, _clock) = test_ctx(404);
    let cfg = TokenPolicyConfig::default();
    let dev_vault = VaultName::new("acme-dev").expect("dev vault");
    let prod_vault = VaultName::new("acme-prod").expect("prod vault");

    // Creating a Selected token with an empty allowlist fails upfront.
    let empty_err = mint_token(
        prod_vault.clone(),
        "bad-svc",
        ScopeAccess::Selected(BTreeSet::new()),
        &cfg,
        &ctx,
    )
    .expect_err("empty selected allowlist must fail");
    assert!(matches!(empty_err, SecretsError::InvalidRequest(_)));

    // Mint an `All` token bound to `acme-prod`, a `Selected(["dev", "prod"])`
    // token bound to `acme-prod`, and an `All` token bound to `acme-dev`.
    let prod_all = mint_token(
        prod_vault.clone(),
        "prod-admin-runner",
        ScopeAccess::All,
        &cfg,
        &ctx,
    )
    .expect("mint prod all");
    policy
        .create_token(&prod_all.record)
        .await
        .expect("store prod all");

    let dev_all = mint_token(
        dev_vault.clone(),
        "dev-admin-runner",
        ScopeAccess::All,
        &cfg,
        &ctx,
    )
    .expect("mint dev all");
    policy
        .create_token(&dev_all.record)
        .await
        .expect("store dev all");

    let prod_scopes: BTreeSet<String> = ["shared", "prod"].into_iter().map(String::from).collect();
    let prod_selected = mint_token(
        prod_vault.clone(),
        "prod-worker",
        ScopeAccess::Selected(prod_scopes),
        &cfg,
        &ctx,
    )
    .expect("mint prod selected");
    policy
        .create_token(&prod_selected.record)
        .await
        .expect("store prod selected");

    // Also mint a `Selected(["prod"])` token inside `acme-dev` to prove scope
    // deletion in `acme-prod` never touches tokens in `acme-dev`.
    let dev_same_scope: BTreeSet<String> = ["prod"].into_iter().map(String::from).collect();
    let dev_selected = mint_token(
        dev_vault.clone(),
        "dev-worker-same-scope",
        ScopeAccess::Selected(dev_same_scope),
        &cfg,
        &ctx,
    )
    .expect("mint dev selected");
    policy
        .create_token(&dev_selected.record)
        .await
        .expect("store dev selected");

    // Cross-vault isolation: `acme-dev` token NEVER accesses `acme-prod`, even with `All`!
    let cross_vault_err = policy
        .authorize(dev_all.raw_token.expose(), &prod_vault, "prod")
        .await
        .expect_err("dev token must be denied acme-prod");
    assert!(matches!(cross_vault_err, SecretsError::Forbidden(_)));

    let reverse_cross_err = policy
        .authorize(prod_all.raw_token.expose(), &dev_vault, "dev")
        .await
        .expect_err("prod token must be denied acme-dev");
    assert!(matches!(reverse_cross_err, SecretsError::Forbidden(_)));

    // `All` token accesses any scope inside its own vault.
    policy
        .authorize(prod_all.raw_token.expose(), &prod_vault, "staging")
        .await
        .expect("All token accesses staging in its own vault");

    // `Selected` token accesses shared and prod inside acme-prod, but is denied staging.
    policy
        .authorize(prod_selected.raw_token.expose(), &prod_vault, "shared")
        .await
        .expect("selected accesses shared");
    policy
        .authorize(prod_selected.raw_token.expose(), &prod_vault, "prod")
        .await
        .expect("selected accesses prod");
    let denied = policy
        .authorize(prod_selected.raw_token.expose(), &prod_vault, "staging")
        .await
        .expect_err("selected must be denied staging");
    assert!(matches!(denied, SecretsError::Forbidden(_)));

    // Removing one of two scopes keeps the token active for the remaining scope.
    let after_first = remove_scope_with_audit(
        policy.as_ref(),
        audit.as_ref(),
        "owner",
        &prod_selected.record.token_id,
        "shared",
        &ctx,
    )
    .await
    .expect("remove shared")
    .expect("token exists");
    assert!(!after_first.revoked);
    policy
        .authorize(prod_selected.raw_token.expose(), &prod_vault, "prod")
        .await
        .expect("still allowed for prod");
    assert!(matches!(
        policy
            .authorize(prod_selected.raw_token.expose(), &prod_vault, "shared")
            .await
            .expect_err("shared removed"),
        SecretsError::Forbidden(_)
    ));

    // Deleting scope `prod` in `acme-prod` immediately revokes `prod_selected`
    // while leaving `dev_selected` (in `acme-dev`) completely untouched!
    let revoked = on_scope_deleted_with_audit(
        policy.as_ref(),
        audit.as_ref(),
        &prod_vault,
        "owner",
        "prod",
        &ctx,
    )
    .await
    .expect("cascade delete prod in acme-prod");
    assert_eq!(revoked.len(), 1);
    assert_eq!(revoked[0].token_id, prod_selected.record.token_id);
    assert!(revoked[0].revoked);
    assert_eq!(
        revoked[0].revoked_reason.as_deref(),
        Some(EMPTY_ALLOWLIST_REVOKED_REASON)
    );

    // `dev_selected` in `acme-dev` remains active!
    policy
        .authorize(dev_selected.raw_token.expose(), &dev_vault, "prod")
        .await
        .expect("acme-dev token must remain active when acme-prod scope is deleted");

    // Revoked token is immediately rejected as Unauthorized on EVERY scope.
    let revoked_err = policy
        .authorize(prod_selected.raw_token.expose(), &prod_vault, "prod")
        .await
        .expect_err("revoked token must be rejected");
    assert!(matches!(revoked_err, SecretsError::Unauthorized(_)));
    let revoked_other = policy
        .authorize(prod_selected.raw_token.expose(), &prod_vault, "shared")
        .await
        .expect_err("revoked token must not escalate to other scopes");
    assert!(matches!(revoked_other, SecretsError::Unauthorized(_)));

    // The `All` token remains active and unaffected by scope deletion.
    policy
        .authorize(prod_all.raw_token.expose(), &prod_vault, "shared")
        .await
        .expect("All token stays active");

    // Audit stream recorded the empty-allowlist revocation event under `acme-prod`.
    let events = audit
        .read_vault_events(AuditReaderRole::PlatformOwner, &prod_vault, 0, 50)
        .await
        .expect("owner reads prod audit");
    assert!(events.iter().any(|event| {
        event.vault == "acme-prod"
            && event.action == "token.revoked"
            && event.outcome == "revoked"
            && event
                .detail
                .as_deref()
                .is_some_and(|detail| detail.contains(EMPTY_ALLOWLIST_REVOKED_REASON))
    }));
}

#[test]
fn memory_token_policy_and_empty_allowlist_revocation() {
    futures_lite::future::block_on(async {
        let policy = Arc::new(MemoryTokenPolicyStore::new());
        let audit = Arc::new(MemoryAuditStream::default());
        exercise_access_policies(policy, audit).await;
    });
}

#[foundation_core::valtron::valtron_test]
async fn sql_token_policy_and_empty_allowlist_revocation() {
    let db = test_turso_store().await;
    let policy = Arc::new(SqlTokenPolicyStore::new(Arc::clone(&db)));
    let audit = Arc::new(SqlAuditStream::new(db, AuditStreamConfig::default()));
    exercise_access_policies(policy, audit).await;
}
