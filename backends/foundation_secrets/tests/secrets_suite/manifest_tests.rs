//! Secret-free YAML Ain't Markup Language (YAML) and Tom's Obvious, Minimal
//! Language (TOML) manifest parsing, mandatory named vaults, and deploy helpers.

#![cfg(not(target_arch = "wasm32"))]

use std::collections::BTreeSet;
use std::sync::Arc;

use foundation_secrets::{
    apply_to_command, build_resolve_request_json, mint_token, parse_resolve_response_json,
    resolve_env_in_memory, resolve_route_path, AuditStreamConfig, ManifestFormat,
    MemoryAuditStream, MemorySecretVaultStore, MemoryTokenPolicyStore, ScopeAccess, SecretManifest,
    SecretName, SecretScope, SecretValue, SecretVault, SecretVaultManager, SecretsError,
    SecretsServiceHandler, TokenPolicyConfig, TokenPolicyStore, VaultName,
};

use crate::common::{test_ctx, test_sealer};

const TOP_LEVEL_YAML: &str = r#"
shared:
  API_BASE_URL: "shared/api_base_url"
  SIGNING_KEY: "shared/signing_key"
dev:
  vault: "acme-dev"
  DATABASE_URL: "dev/database_url"
  SIGNING_KEY: "dev/signing_key"
prod:
  vault: "acme-prod"
  DATABASE_URL: "prod/database_url"
  SIGNING_KEY: "prod/signing_key"
"#;

const NESTED_ENV_YAML: &str = r#"
vault: "acme-default"
shared:
  API_BASE_URL: "shared/api_base_url"
environments:
  staging:
    vault: "acme-staging"
    DATABASE_URL: "staging/database_url"
  qa:
    DATABASE_URL: "qa/database_url"
"#;

const TOP_LEVEL_TOML: &str = r#"
[shared]
API_BASE_URL = "shared/api_base_url"
SIGNING_KEY = "shared/signing_key"

[dev]
vault = "acme-dev"
DATABASE_URL = "dev/database_url"
SIGNING_KEY = "dev/signing_key"

[prod]
vault = "acme-prod"
DATABASE_URL = "prod/database_url"
SIGNING_KEY = "prod/signing_key"
"#;

const NESTED_ENV_TOML: &str = r#"
vault = "acme-default"

[shared]
API_BASE_URL = "shared/api_base_url"

[environments.staging]
vault = "acme-staging"
DATABASE_URL = "staging/database_url"

[environments.qa]
DATABASE_URL = "qa/database_url"
"#;

const MISSING_VAULT_TOML: &str = r#"
[shared]
API_BASE_URL = "shared/api_base_url"

[prod]
DATABASE_URL = "prod/database_url"
"#;

const INVALID_VAULT_YAML: &str = r#"
prod:
  vault: "INVALID_UPPER"
  DATABASE_URL: "prod/database_url"
"#;

const SHARED_VAULT_TOML: &str = r#"
[shared]
vault = "acme-dev"
API_BASE_URL = "shared/api_base_url"
"#;

const DUPLICATE_ENV_TOML: &str = r#"
[prod]
vault = "acme-prod"
DATABASE_URL = "prod/database_url"

[environments.prod]
vault = "acme-prod"
SIGNING_KEY = "prod/signing_key"
"#;

#[test]
fn manifest_requires_valid_named_vault_and_merges_shared_with_env_overrides() {
    let manifest = SecretManifest::parse_yaml(TOP_LEVEL_YAML).expect("parse top-level yaml");
    let prod = manifest.resolve_for_env("prod").expect("resolve prod");
    assert_eq!(prod.vault.as_str(), "acme-prod");
    assert_eq!(prod.env_name, "prod");
    assert_eq!(
        prod.mappings["API_BASE_URL"].to_string(),
        "shared/api_base_url"
    );
    assert_eq!(
        prod.mappings["DATABASE_URL"].to_string(),
        "prod/database_url"
    );
    assert_eq!(prod.mappings["SIGNING_KEY"].to_string(), "prod/signing_key");

    let dev = manifest.resolve_for_env("dev").expect("resolve dev");
    assert_eq!(dev.vault.as_str(), "acme-dev");
    assert_eq!(dev.mappings["SIGNING_KEY"].to_string(), "dev/signing_key");

    // Requesting an undefined environment fails closed.
    let err = manifest
        .resolve_for_env("qa")
        .expect_err("unknown env must fail");
    assert!(matches!(err, SecretsError::Manifest(_)));

    // Missing vault name fails closed with MissingVaultName.
    let no_vault = SecretManifest::parse_toml(MISSING_VAULT_TOML).expect("parse without vault");
    let missing_vault_err = no_vault
        .resolve_for_env("prod")
        .expect_err("missing vault must fail closed");
    assert!(matches!(
        missing_vault_err,
        SecretsError::MissingVaultName(_)
    ));

    // Invalid vault name fails closed with InvalidVaultName.
    let invalid_vault_err = SecretManifest::parse_yaml(INVALID_VAULT_YAML)
        .expect_err("invalid vault name must fail closed");
    assert!(matches!(
        invalid_vault_err,
        SecretsError::InvalidVaultName(_)
    ));

    // Declaring `vault` inside `[shared]` fails closed.
    let shared_vault_err = SecretManifest::parse_toml(SHARED_VAULT_TOML)
        .expect_err("shared section must not declare vault");
    assert!(matches!(shared_vault_err, SecretsError::Manifest(_)));

    // Nested `environments:` layout supports both per-env vault overrides and top-level defaults.
    let nested = SecretManifest::parse_yaml(NESTED_ENV_YAML).expect("parse nested yaml");
    let staging = nested.resolve_for_env("staging").expect("resolve staging");
    assert_eq!(staging.vault.as_str(), "acme-staging");
    let qa = nested.resolve_for_env("qa").expect("resolve qa");
    assert_eq!(qa.vault.as_str(), "acme-default");
}

#[test]
#[allow(clippy::too_many_lines)]
fn resolve_env_in_memory_enforces_vault_lock_token_vault_and_injects_into_command() {
    futures_lite::future::block_on(async {
        let (ctx, _clock) = test_ctx(505);
        let store = Arc::new(MemorySecretVaultStore::new());
        let audit = Arc::new(MemoryAuditStream::default());
        let policy = Arc::new(MemoryTokenPolicyStore::new());

        let prod_name = VaultName::new("acme-prod").expect("prod vault");
        let dev_name = VaultName::new("acme-dev").expect("dev vault");

        let prod_vault = SecretVault::new(
            prod_name.clone(),
            Arc::clone(&store),
            test_sealer("kek-prod", 9, &ctx),
            Arc::clone(&audit),
            ctx.clone(),
        )
        .with_environment("prod");
        prod_vault
            .ensure_registered()
            .await
            .expect("register prod vault");

        let dev_vault = SecretVault::new(
            dev_name.clone(),
            store,
            test_sealer("kek-dev", 8, &ctx),
            audit,
            ctx.clone(),
        )
        .with_environment("dev");
        dev_vault
            .ensure_registered()
            .await
            .expect("register dev vault");

        let manifest = SecretManifest::parse_yaml(TOP_LEVEL_YAML).expect("parse yaml");

        let prod_token = mint_token(
            prod_name.clone(),
            "prod-deployer",
            ScopeAccess::All,
            &TokenPolicyConfig::default(),
            &ctx,
        )
        .expect("mint prod token");
        policy
            .create_token(&prod_token.record)
            .await
            .expect("store prod token");

        let dev_token = mint_token(
            dev_name.clone(),
            "dev-deployer",
            ScopeAccess::All,
            &TokenPolicyConfig::default(),
            &ctx,
        )
        .expect("mint dev token");
        policy
            .create_token(&dev_token.record)
            .await
            .expect("store dev token");

        // Seed only 2 of the 3 required prod secrets -> fails closed with MissingMappedSecret.
        prod_vault
            .put_secret(
                "owner",
                &SecretScope::new("shared").expect("scope"),
                &SecretName::new("api_base_url").expect("name"),
                &SecretValue::new("https://api.prod.test"),
            )
            .await
            .expect("put prod shared api_base_url");
        prod_vault
            .put_secret(
                "owner",
                &SecretScope::new("prod").expect("scope"),
                &SecretName::new("signing_key").expect("name"),
                &SecretValue::new("prod-signing-value"),
            )
            .await
            .expect("put prod signing_key");

        // Seed different `shared/api_base_url` in `acme-dev` to prove `--env prod`
        // NEVER reads from `acme-dev`.
        dev_vault
            .put_secret(
                "owner",
                &SecretScope::new("shared").expect("scope"),
                &SecretName::new("api_base_url").expect("name"),
                &SecretValue::new("https://api.dev.test"),
            )
            .await
            .expect("put dev shared api_base_url");

        // Resolving `dev` against `acme-prod` fails closed with EnvironmentMismatch!
        let lock_err = resolve_env_in_memory(
            &manifest,
            "dev",
            &prod_vault,
            policy.as_ref(),
            prod_token.raw_token.expose(),
        )
        .await
        .expect_err("dev env must fail against prod-locked vault");
        assert!(matches!(lock_err, SecretsError::EnvironmentMismatch { .. }));

        // Using `acme-dev` token against `acme-prod` fails closed with Forbidden!
        let cross_token_err = resolve_env_in_memory(
            &manifest,
            "prod",
            &prod_vault,
            policy.as_ref(),
            dev_token.raw_token.expose(),
        )
        .await
        .expect_err("dev token must fail against acme-prod");
        assert!(matches!(cross_token_err, SecretsError::Forbidden(_)));

        let missing = resolve_env_in_memory(
            &manifest,
            "prod",
            &prod_vault,
            policy.as_ref(),
            prod_token.raw_token.expose(),
        )
        .await
        .expect_err("missing prod/database_url must fail closed");
        assert!(matches!(
            missing,
            SecretsError::MissingMappedSecret { ref vault, ref env_var, .. }
            if vault == "acme-prod" && env_var == "DATABASE_URL"
        ));

        // Seed the final mapped secret -> resolves cleanly in memory from `acme-prod`!
        prod_vault
            .put_secret(
                "owner",
                &SecretScope::new("prod").expect("scope"),
                &SecretName::new("database_url").expect("name"),
                &SecretValue::new("postgres://prod.internal/app"),
            )
            .await
            .expect("put database_url");

        // Token allowed only for `shared` in `acme-prod` is denied `prod`.
        let shared_only: BTreeSet<String> = ["shared"].into_iter().map(String::from).collect();
        let restricted = mint_token(
            prod_name.clone(),
            "restricted",
            ScopeAccess::Selected(shared_only),
            &TokenPolicyConfig::default(),
            &ctx,
        )
        .expect("mint restricted");
        policy
            .create_token(&restricted.record)
            .await
            .expect("store restricted");
        let forbidden = resolve_env_in_memory(
            &manifest,
            "prod",
            &prod_vault,
            policy.as_ref(),
            restricted.raw_token.expose(),
        )
        .await
        .expect_err("restricted token cannot resolve prod");
        assert!(matches!(forbidden, SecretsError::Forbidden(_)));

        // Authorized token resolves all 3 variables directly into zeroizing memory.
        let resolved = resolve_env_in_memory(
            &manifest,
            "prod",
            &prod_vault,
            policy.as_ref(),
            prod_token.raw_token.expose(),
        )
        .await
        .expect("resolve prod env");
        assert_eq!(resolved.len(), 3);
        assert_eq!(resolved.get("API_BASE_URL"), Some("https://api.prod.test"));
        assert_eq!(resolved.get("SIGNING_KEY"), Some("prod-signing-value"));
        assert_eq!(
            resolved.get("DATABASE_URL"),
            Some("postgres://prod.internal/app")
        );

        let debug_text = format!("{resolved:?}");
        assert!(!debug_text.contains("prod-signing-value"));
        assert!(!debug_text.contains("postgres://prod.internal/app"));

        // Inject directly into a native child process environment without touching disk.
        #[cfg(windows)]
        let mut command = {
            let mut cmd = std::process::Command::new("cmd.exe");
            cmd.args(["/D", "/C", "set"]);
            cmd
        };
        #[cfg(not(windows))]
        let mut command = std::process::Command::new("/usr/bin/env");
        command.env_clear();
        apply_to_command(&mut command, &resolved);
        let output = command.output().expect("run env child process");
        assert!(output.status.success());
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(stdout.contains("SIGNING_KEY=prod-signing-value"));
        assert!(stdout.contains("DATABASE_URL=postgres://prod.internal/app"));
    });
}

#[test]
fn toml_manifest_supports_top_level_and_nested_environments_and_format_detection() {
    assert_eq!(
        ManifestFormat::from_extension("yaml").expect("yaml"),
        ManifestFormat::Yaml
    );
    assert_eq!(
        ManifestFormat::from_extension(".YML").expect(".YML"),
        ManifestFormat::Yaml
    );
    assert_eq!(
        ManifestFormat::from_extension("toml").expect("toml"),
        ManifestFormat::Toml
    );
    assert_eq!(
        ManifestFormat::from_extension(".TOML").expect(".TOML"),
        ManifestFormat::Toml
    );
    assert!(matches!(
        ManifestFormat::from_extension("json"),
        Err(SecretsError::Manifest(_))
    ));

    let toml_manifest =
        SecretManifest::parse_str(TOP_LEVEL_TOML, ManifestFormat::Toml).expect("parse toml");
    let yaml_manifest =
        SecretManifest::parse_str(TOP_LEVEL_YAML, ManifestFormat::Yaml).expect("parse yaml");
    assert_eq!(toml_manifest, yaml_manifest);

    let nested_toml = SecretManifest::parse_toml(NESTED_ENV_TOML).expect("parse nested toml");
    let nested_yaml = SecretManifest::parse_yaml(NESTED_ENV_YAML).expect("parse nested yaml");
    assert_eq!(nested_toml, nested_yaml);

    let dup = SecretManifest::parse_toml(DUPLICATE_ENV_TOML)
        .expect_err("duplicate environment fails closed");
    assert!(matches!(dup, SecretsError::Manifest(_)));
}

#[test]
#[allow(clippy::too_many_lines)]
fn deploy_helpers_and_service_binding_resolve_round_trip() {
    futures_lite::future::block_on(async {
        let (ctx, _clock) = test_ctx(616);
        let store = Arc::new(MemorySecretVaultStore::new());
        let audit = Arc::new(MemoryAuditStream::default());
        let policy = Arc::new(MemoryTokenPolicyStore::new());
        let prod_name = VaultName::new("acme-prod").expect("prod vault");

        let manager = Arc::new(SecretVaultManager::new(store, audit, ctx.clone()));
        manager
            .register_vault_sealer(
                prod_name.clone(),
                test_sealer("kek-binding", 17, &ctx),
                Vec::new(),
            )
            .expect("register sealer");
        manager
            .create_vault(
                "owner",
                prod_name.clone(),
                Some("prod".to_string()),
                Some("kek-binding".to_string()),
            )
            .await
            .expect("create prod vault");

        let owner_token = SecretValue::new("owner-binding-token");
        let handler = SecretsServiceHandler::new(
            Arc::clone(&manager),
            Arc::clone(&policy),
            &owner_token,
            TokenPolicyConfig::default(),
            AuditStreamConfig::default(),
        );

        let scopes: BTreeSet<String> = ["shared", "prod"].into_iter().map(String::from).collect();
        let svc_token = mint_token(
            prod_name.clone(),
            "caller-worker",
            ScopeAccess::Selected(scopes),
            &TokenPolicyConfig::default(),
            &ctx,
        )
        .expect("mint service token");
        policy
            .create_token(&svc_token.record)
            .await
            .expect("store token");

        let prod_vault = manager.open_vault(&prod_name).await.expect("open prod");
        prod_vault
            .put_secret(
                "owner",
                &SecretScope::new("shared").expect("scope"),
                &SecretName::new("api_base_url").expect("name"),
                &SecretValue::new("https://api.service.test"),
            )
            .await
            .expect("put api_base_url");
        prod_vault
            .put_secret(
                "owner",
                &SecretScope::new("shared").expect("scope"),
                &SecretName::new("signing_key").expect("name"),
                &SecretValue::new("shared-signing-key"),
            )
            .await
            .expect("put shared signing_key");
        prod_vault
            .put_secret(
                "owner",
                &SecretScope::new("prod").expect("scope"),
                &SecretName::new("signing_key").expect("name"),
                &SecretValue::new("prod-signing-key"),
            )
            .await
            .expect("put prod signing_key");

        let manifest = SecretManifest::parse_toml(TOP_LEVEL_TOML).expect("parse toml");
        let plan = manifest.resolve_for_env("prod").expect("plan");
        let route = resolve_route_path(&plan.vault);
        assert_eq!(route, "/internal/vaults/acme-prod/secrets/resolve");

        let request_json = build_resolve_request_json(&manifest, "prod").expect("build request");
        let svc_hdr = format!("Bearer {}", svc_token.raw_token.expose());

        // Missing prod/database_url fails closed with 404.
        let missing_resp = handler
            .dispatch(
                "POST",
                &route,
                Some(&svc_hdr),
                request_json.as_bytes(),
                &ctx,
            )
            .await;
        assert_eq!(missing_resp.status, 404);
        let missing_body = serde_json::to_string(&missing_resp.body).expect("serialize error body");
        let parsed_err =
            parse_resolve_response_json(&missing_body).expect_err("error payload must fail");
        assert!(matches!(parsed_err, SecretsError::InvalidRequest(_)));

        // Seed prod/database_url and verify full round-trip + deploy helpers.
        prod_vault
            .put_secret(
                "owner",
                &SecretScope::new("prod").expect("scope"),
                &SecretName::new("database_url").expect("name"),
                &SecretValue::new("postgres://prod.service.test/db"),
            )
            .await
            .expect("put database_url");

        let ok_resp = handler
            .dispatch(
                "POST",
                &route,
                Some(&svc_hdr),
                request_json.as_bytes(),
                &ctx,
            )
            .await;
        assert_eq!(ok_resp.status, 200);
        let ok_body = serde_json::to_string(&ok_resp.body).expect("serialize ok body");
        let resolved = parse_resolve_response_json(&ok_body).expect("parse resolved env");
        assert_eq!(resolved.len(), 3);
        assert_eq!(
            resolved.get("API_BASE_URL"),
            Some("https://api.service.test")
        );
        assert_eq!(resolved.get("SIGNING_KEY"), Some("prod-signing-key"));
        assert_eq!(
            resolved.get("DATABASE_URL"),
            Some("postgres://prod.service.test/db")
        );

        let pairs: Vec<(&str, &str)> = resolved.iter_secret_pairs().collect();
        assert_eq!(
            pairs,
            vec![
                ("API_BASE_URL", "https://api.service.test"),
                ("DATABASE_URL", "postgres://prod.service.test/db"),
                ("SIGNING_KEY", "prod-signing-key"),
            ]
        );

        let bulk_json = resolved
            .to_wrangler_bulk_json()
            .expect("encode wrangler bulk json");
        let decoded: serde_json::Value =
            serde_json::from_str(&bulk_json).expect("decode bulk json");
        assert_eq!(decoded["API_BASE_URL"], "https://api.service.test");
        assert_eq!(decoded["DATABASE_URL"], "postgres://prod.service.test/db");
        assert_eq!(decoded["SIGNING_KEY"], "prod-signing-key");
    });
}
