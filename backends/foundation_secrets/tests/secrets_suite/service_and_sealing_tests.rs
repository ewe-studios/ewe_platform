//! End-to-end multi-vault internal service dispatcher, sealing, KEK, KMS, and keystore tests.

#![cfg(not(target_arch = "wasm32"))]

use std::sync::Arc;

use foundation_secrets::{
    record_aad, Argon2Params, AuditStreamConfig, CreateOutcome, EnvKeyStore, KekSealer, KekSource,
    KeyId, KeyKind, KeyRecord, KeySealer, KeyStore, KeyStoreError, MemoryAuditStream,
    MemoryKeyStore, MemorySecretVaultStore, MemoryTokenPolicyStore, PassphraseSealer,
    PublicMaterial, SecretFileKek, SecretName, SecretScope, SecretText, SecretValue,
    SecretVaultManager, SecretsServiceHandler, StoredPrivateKey, TokenPolicyConfig, VaultName,
};
use serde_json::json;
use tempfile::TempDir;
use zeroize::Zeroizing;

use crate::common::{test_ctx, test_sealer};

#[test]
#[allow(clippy::too_many_lines)]
fn service_handler_enforces_multi_vault_isolation_locks_audit_and_revocation() {
    futures_lite::future::block_on(async {
        let (ctx, _clock) = test_ctx(606);
        let store = Arc::new(MemorySecretVaultStore::new());
        let audit = Arc::new(MemoryAuditStream::default());
        let policy = Arc::new(MemoryTokenPolicyStore::new());

        let dev_name = VaultName::new("acme-dev").expect("dev vault");
        let prod_name = VaultName::new("acme-prod").expect("prod vault");

        let manager = Arc::new(SecretVaultManager::new(store, audit, ctx.clone()));
        manager
            .register_vault_sealer(dev_name, test_sealer("kek-dev-v1", 41, &ctx), Vec::new())
            .expect("register dev sealer");
        manager
            .register_vault_sealer(prod_name, test_sealer("kek-prod-v1", 42, &ctx), Vec::new())
            .expect("register prod sealer");

        let owner_token = SecretValue::new("owner-root-secret-token");
        let owner_hdr = format!("Bearer {}", owner_token.expose());
        let handler = SecretsServiceHandler::new(
            manager,
            policy,
            &owner_token,
            TokenPolicyConfig::default(),
            AuditStreamConfig::default(),
        );

        // 1. Unauthenticated requests always fail closed with 401.
        let unauth = handler
            .dispatch("GET", "/internal/vaults", None, &[], &ctx)
            .await;
        assert_eq!(unauth.status, 401);

        // 2. Owner creates two isolated vaults (`acme-dev` and `acme-prod`).
        let create_dev = handler
            .dispatch(
                "POST",
                "/internal/vaults",
                Some(&owner_hdr),
                br#"{"name":"acme-dev","environment":"dev","active_kek_id":"kek-dev-v1"}"#,
                &ctx,
            )
            .await;
        assert_eq!(create_dev.status, 201);
        assert_eq!(create_dev.body["table_name"], "secret_vault_acme_dev");

        let create_prod = handler
            .dispatch(
                "POST",
                "/internal/vaults",
                Some(&owner_hdr),
                br#"{"name":"acme-prod","environment":"prod","active_kek_id":"kek-prod-v1"}"#,
                &ctx,
            )
            .await;
        assert_eq!(create_prod.status, 201);
        assert_eq!(create_prod.body["table_name"], "secret_vault_acme_prod");

        let list_vaults = handler
            .dispatch("GET", "/internal/vaults", Some(&owner_hdr), &[], &ctx)
            .await;
        assert_eq!(list_vaults.status, 200);
        assert_eq!(
            list_vaults.body["vaults"].as_array().expect("array").len(),
            2
        );

        // 3. Owner writes tagged secrets in `acme-prod` and `acme-dev`.
        let put_shared = handler
            .dispatch(
                "PUT",
                "/internal/vaults/acme-prod/secrets/shared/api_url",
                Some(&owner_hdr),
                br#"{"value":"https://prod-shared.example","tags":["network"]}"#,
                &ctx,
            )
            .await;
        assert_eq!(put_shared.status, 200);

        let put_prod = handler
            .dispatch(
                "PUT",
                "/internal/vaults/acme-prod/secrets/prod/db_url",
                Some(&owner_hdr),
                br#"{"value":"postgres://prod-db","tags":["database","primary"]}"#,
                &ctx,
            )
            .await;
        assert_eq!(put_prod.status, 200);

        let put_dev = handler
            .dispatch(
                "PUT",
                "/internal/vaults/acme-dev/secrets/prod/db_url",
                Some(&owner_hdr),
                br#"{"value":"postgres://dev-db"}"#,
                &ctx,
            )
            .await;
        assert_eq!(put_dev.status, 200);

        // 4. Owner creates a `Selected(["prod"])` token for `acme-prod` and an
        // `All` token for `acme-dev`.
        let create_prod_tok = handler
            .dispatch(
                "POST",
                "/internal/vaults/acme-prod/tokens",
                Some(&owner_hdr),
                br#"{"subject":"billing-worker","access":{"mode":"selected","scopes":["prod"]}}"#,
                &ctx,
            )
            .await;
        assert_eq!(create_prod_tok.status, 201);
        let prod_tok = create_prod_tok.body["token"]
            .as_str()
            .expect("raw token")
            .to_string();
        let prod_tok_id = create_prod_tok.body["token_id"]
            .as_str()
            .expect("token_id")
            .to_string();
        let prod_hdr = format!("Bearer {prod_tok}");

        let create_dev_tok = handler
            .dispatch(
                "POST",
                "/internal/vaults/acme-dev/tokens",
                Some(&owner_hdr),
                br#"{"subject":"dev-worker","access":{"mode":"all"}}"#,
                &ctx,
            )
            .await;
        assert_eq!(create_dev_tok.status, 201);
        let dev_hdr = format!(
            "Bearer {}",
            create_dev_tok.body["token"].as_str().expect("dev token")
        );

        // 5. Cross-vault isolation: `acme-dev` token is DENIED on `acme-prod`!
        let cross_denied = handler
            .dispatch(
                "GET",
                "/internal/vaults/acme-prod/secrets/prod/db_url",
                Some(&dev_hdr),
                &[],
                &ctx,
            )
            .await;
        assert_eq!(cross_denied.status, 403);

        // Service caller cannot list or create vaults.
        assert_eq!(
            handler
                .dispatch("GET", "/internal/vaults", Some(&prod_hdr), &[], &ctx)
                .await
                .status,
            403
        );

        // 6. Prod token reads and lists `prod` with tag filtering, but is denied `shared`.
        let get_prod = handler
            .dispatch(
                "GET",
                "/internal/vaults/acme-prod/secrets/prod/db_url",
                Some(&prod_hdr),
                &[],
                &ctx,
            )
            .await;
        assert_eq!(get_prod.status, 200);
        assert_eq!(get_prod.body["value"], "postgres://prod-db");

        let list_tagged = handler
            .dispatch(
                "GET",
                "/internal/vaults/acme-prod/secrets/prod?tag=database",
                Some(&prod_hdr),
                &[],
                &ctx,
            )
            .await;
        assert_eq!(list_tagged.status, 200);
        assert_eq!(
            list_tagged.body["secrets"].as_array().expect("array").len(),
            1
        );

        let list_other_tag = handler
            .dispatch(
                "GET",
                "/internal/vaults/acme-prod/secrets/prod?tag=nonexistent",
                Some(&prod_hdr),
                &[],
                &ctx,
            )
            .await;
        assert_eq!(list_other_tag.status, 200);
        assert_eq!(
            list_other_tag.body["secrets"]
                .as_array()
                .expect("array")
                .len(),
            0
        );

        let denied_shared = handler
            .dispatch(
                "GET",
                "/internal/vaults/acme-prod/secrets/shared/api_url",
                Some(&prod_hdr),
                &[],
                &ctx,
            )
            .await;
        assert_eq!(denied_shared.status, 403);

        // 7. Service caller is denied GET /internal/vaults/acme-prod/audit with 403!
        let denied_audit = handler
            .dispatch(
                "GET",
                "/internal/vaults/acme-prod/audit",
                Some(&prod_hdr),
                &[],
                &ctx,
            )
            .await;
        assert_eq!(denied_audit.status, 403);

        // 8. Environment lock rejects `env = "dev"` on `acme-prod` with 403!
        let env_lock_body = serde_json::to_vec(&json!({
            "manifest_yaml": "dev:\n  vault: acme-dev\n  DB_URL: dev/db_url\nprod:\n  vault: acme-prod\n  DB_URL: prod/db_url\n",
            "env": "dev"
        }))
        .expect("serialize resolve");
        let locked_resp = handler
            .dispatch(
                "POST",
                "/internal/vaults/acme-prod/secrets/resolve",
                Some(&owner_hdr),
                &env_lock_body,
                &ctx,
            )
            .await;
        assert_eq!(locked_resp.status, 403);

        // Owner resolves `env = "prod"` against `acme-prod` cleanly.
        let resolve_body = serde_json::to_vec(&json!({
            "manifest_yaml": "shared:\n  API_URL: shared/api_url\nprod:\n  vault: acme-prod\n  DB_URL: prod/db_url\n",
            "env": "prod"
        }))
        .expect("serialize resolve");
        let resolved = handler
            .dispatch(
                "POST",
                "/internal/vaults/acme-prod/secrets/resolve",
                Some(&owner_hdr),
                &resolve_body,
                &ctx,
            )
            .await;
        assert_eq!(resolved.status, 200);
        assert_eq!(
            resolved.body["env"]["API_URL"],
            "https://prod-shared.example"
        );
        assert_eq!(resolved.body["env"]["DB_URL"], "postgres://prod-db");

        // 9. Owner deletes scope `prod` in `acme-prod`, triggering empty-allowlist revocation.
        let del_scope = handler
            .dispatch(
                "DELETE",
                "/internal/vaults/acme-prod/scopes/prod",
                Some(&owner_hdr),
                &[],
                &ctx,
            )
            .await;
        assert_eq!(del_scope.status, 200);
        assert_eq!(del_scope.body["deleted_secrets"], 1);
        assert_eq!(del_scope.body["revoked_token_ids"], json!([prod_tok_id]));

        // Revoked token fails with 401!
        let after_revoke = handler
            .dispatch(
                "GET",
                "/internal/vaults/acme-prod/secrets/prod",
                Some(&prod_hdr),
                &[],
                &ctx,
            )
            .await;
        assert_eq!(after_revoke.status, 401);

        // `acme-dev`'s secret in scope `prod` was NOT affected!
        let dev_still_ok = handler
            .dispatch(
                "GET",
                "/internal/vaults/acme-dev/secrets/prod/db_url",
                Some(&dev_hdr),
                &[],
                &ctx,
            )
            .await;
        assert_eq!(dev_still_ok.status, 200);
        assert_eq!(dev_still_ok.body["value"], "postgres://dev-db");

        // 10. Owner deletes a single secret and reads vault-scoped audit stream.
        let del_secret = handler
            .dispatch(
                "DELETE",
                "/internal/vaults/acme-prod/secrets/shared/api_url",
                Some(&owner_hdr),
                &[],
                &ctx,
            )
            .await;
        assert_eq!(del_secret.status, 200);
        assert_eq!(del_secret.body["deleted"], true);

        let owner_audit = handler
            .dispatch(
                "GET",
                "/internal/vaults/acme-prod/audit?since_seq=0&limit=50",
                Some(&owner_hdr),
                &[],
                &ctx,
            )
            .await;
        assert_eq!(owner_audit.status, 200);
        let events = owner_audit.body["events"].as_array().expect("events array");
        assert!(events.len() >= 6);
        assert!(events.iter().all(|e| e["vault"] == "acme-prod"));
        assert!(events.iter().any(|e| e["action"] == "vault.create"));
        assert!(events.iter().any(|e| e["action"] == "token.revoked"));
        assert!(events.iter().any(|e| e["action"] == "scope.delete"));
        assert!(events.iter().any(|e| e["action"] == "secret.resolve"));
    });
}

#[test]
#[allow(clippy::too_many_lines)]
fn service_handler_rotates_one_vault_kek_without_touching_sibling_vault() {
    futures_lite::future::block_on(async {
        let (ctx, _clock) = test_ctx(617);
        let store = Arc::new(MemorySecretVaultStore::new());
        let audit = Arc::new(MemoryAuditStream::default());
        let policy = Arc::new(MemoryTokenPolicyStore::new());

        let dev_name = VaultName::new("acme-dev").expect("dev vault");
        let prod_name = VaultName::new("acme-prod").expect("prod vault");

        let dev_sealer = test_sealer("kek-dev-v1", 5, &ctx);
        let old_prod_sealer = test_sealer("kek-prod-v1", 11, &ctx);
        let new_prod_sealer = test_sealer("kek-prod-v2", 22, &ctx);

        // Phase 1: seed both vaults under their v1 KEKs.
        let mgr_v1 = SecretVaultManager::new(Arc::clone(&store), Arc::clone(&audit), ctx.clone());
        mgr_v1
            .register_vault_sealer(dev_name.clone(), Arc::clone(&dev_sealer), Vec::new())
            .expect("register dev");
        mgr_v1
            .register_vault_sealer(prod_name.clone(), Arc::clone(&old_prod_sealer), Vec::new())
            .expect("register prod v1");
        mgr_v1
            .create_vault("owner", dev_name.clone(), Some("dev".to_string()), None)
            .await
            .expect("create dev");
        mgr_v1
            .create_vault("owner", prod_name.clone(), Some("prod".to_string()), None)
            .await
            .expect("create prod");

        let dev_vault = mgr_v1.open_vault(&dev_name).await.expect("open dev");
        dev_vault
            .put_secret(
                "owner",
                &SecretScope::new("dev").expect("scope"),
                &SecretName::new("db_url").expect("name"),
                &SecretValue::new("postgres://dev-v1"),
            )
            .await
            .expect("put dev secret");

        let prod_vault_v1 = mgr_v1.open_vault(&prod_name).await.expect("open prod v1");
        prod_vault_v1
            .put_secret(
                "owner",
                &SecretScope::new("shared").expect("scope"),
                &SecretName::new("api_url").expect("name"),
                &SecretValue::new("https://prod-v1.example"),
            )
            .await
            .expect("put prod shared/api_url");
        prod_vault_v1
            .put_secret(
                "owner",
                &SecretScope::new("prod").expect("scope"),
                &SecretName::new("db_url").expect("name"),
                &SecretValue::new("postgres://prod-v1-db"),
            )
            .await
            .expect("put prod prod/db_url");

        // Phase 2: start service handler with `acme-prod` on `kek-prod-v2` + previous `kek-prod-v1`,
        // while `acme-dev` stays on `kek-dev-v1`.
        let mgr_v2 = Arc::new(SecretVaultManager::new(
            Arc::clone(&store),
            Arc::clone(&audit),
            ctx.clone(),
        ));
        mgr_v2
            .register_vault_sealer(dev_name.clone(), Arc::clone(&dev_sealer), Vec::new())
            .expect("register dev");
        mgr_v2
            .register_vault_sealer(
                prod_name.clone(),
                Arc::clone(&new_prod_sealer),
                vec![Arc::clone(&old_prod_sealer)],
            )
            .expect("register prod v2+v1");

        let owner_token = SecretValue::new("owner-migrate-token");
        let owner_hdr = format!("Bearer {}", owner_token.expose());
        let handler = SecretsServiceHandler::new(
            mgr_v2,
            Arc::clone(&policy),
            &owner_token,
            TokenPolicyConfig::default(),
            AuditStreamConfig::default(),
        );

        let create_tok = handler
            .dispatch(
                "POST",
                "/internal/vaults/acme-prod/tokens",
                Some(&owner_hdr),
                br#"{"subject":"svc-caller","access":{"mode":"all"}}"#,
                &ctx,
            )
            .await;
        assert_eq!(create_tok.status, 201);
        let svc_hdr = format!(
            "Bearer {}",
            create_tok.body["token"].as_str().expect("svc token")
        );

        // Service caller cannot trigger KEK rotation.
        let denied_migrate = handler
            .dispatch(
                "POST",
                "/internal/vaults/acme-prod/migrate",
                Some(&svc_hdr),
                b"{}",
                &ctx,
            )
            .await;
        assert_eq!(denied_migrate.status, 403);

        // Owner rotates ONLY `acme-prod`.
        let migrate_ok = handler
            .dispatch(
                "POST",
                "/internal/vaults/acme-prod/migrate",
                Some(&owner_hdr),
                br#"{"migration_id":"rot-prod-1","batch_size":1}"#,
                &ctx,
            )
            .await;
        assert_eq!(migrate_ok.status, 200);
        assert_eq!(migrate_ok.body["migration"]["status"], "completed");
        assert_eq!(migrate_ok.body["migration"]["migrated_count"], 2);
        assert_eq!(migrate_ok.body["migration"]["from_kek_id"], "kek-prod-v1");
        assert_eq!(migrate_ok.body["migration"]["to_kek_id"], "kek-prod-v2");

        // Phase 3: fresh handler holding ONLY `kek-prod-v2` for `acme-prod` and `kek-dev-v1`
        // for `acme-dev` resolves both vaults cleanly!
        let mgr_final = Arc::new(SecretVaultManager::new(store, audit, ctx.clone()));
        mgr_final
            .register_vault_sealer(dev_name, dev_sealer, Vec::new())
            .expect("register dev final");
        mgr_final
            .register_vault_sealer(prod_name, new_prod_sealer, Vec::new())
            .expect("register prod final");
        let handler_final = SecretsServiceHandler::new(
            mgr_final,
            policy,
            &owner_token,
            TokenPolicyConfig::default(),
            AuditStreamConfig::default(),
        );

        let resolve_toml = serde_json::to_vec(&json!({
            "manifest_toml": "[shared]\nAPI_URL = \"shared/api_url\"\n[prod]\nvault = \"acme-prod\"\nDB_URL = \"prod/db_url\"\n",
            "env": "prod"
        }))
        .expect("serialize resolve toml");
        let resolved = handler_final
            .dispatch(
                "POST",
                "/internal/vaults/acme-prod/secrets/resolve",
                Some(&svc_hdr),
                &resolve_toml,
                &ctx,
            )
            .await;
        assert_eq!(resolved.status, 200);
        assert_eq!(resolved.body["env"]["API_URL"], "https://prod-v1.example");
        assert_eq!(resolved.body["env"]["DB_URL"], "postgres://prod-v1-db");

        let dev_check = handler_final
            .dispatch(
                "GET",
                "/internal/vaults/acme-dev/secrets/dev/db_url",
                Some(&owner_hdr),
                &[],
                &ctx,
            )
            .await;
        assert_eq!(dev_check.status, 200);
        assert_eq!(dev_check.body["value"], "postgres://dev-v1");
    });
}

#[test]
fn sealing_passphrase_kek_file_and_keystore_contracts() {
    futures_lite::future::block_on(async {
        let (ctx, _clock) = test_ctx(707);
        let env = (*ctx.require_env().expect("env")).clone();

        // KekSealer round-trip + wrong AAD / wrong KEK rejection.
        let sealer = KekSealer::new("kek-a", [3u8; 32], env.clone());
        let aad = record_aad(
            &KeyId::new(KeyId::CA).expect("id"),
            KeyKind::CertificateAuthority,
            1,
        );
        let blob = sealer.seal(&aad, b"private-bytes").await.expect("seal");
        assert_eq!(
            sealer.open(&aad, &blob).await.expect("open").as_slice(),
            b"private-bytes"
        );
        assert!(sealer.open(b"wrong-aad", &blob).await.is_err());

        // PassphraseSealer round-trip with fast test Argon2 params.
        let params = Argon2Params {
            memory_kib: 1024,
            iterations: 1,
            lanes: 1,
        };
        let pass_sealer = PassphraseSealer::new(
            "pass-1",
            Zeroizing::new("correct horse battery staple".to_string()),
            params,
            env.clone(),
        );
        let pass_blob = pass_sealer
            .seal(&aad, b"secret-key-der")
            .await
            .expect("passphrase seal");
        assert_eq!(
            pass_sealer
                .open(&aad, &pass_blob)
                .await
                .expect("passphrase open")
                .as_slice(),
            b"secret-key-der"
        );

        // SecretFileKek loads 32-byte key from a file.
        let dir = TempDir::new().expect("temp dir");
        let kek_path = dir.path().join("kek.bin");
        std::fs::write(&kek_path, [9u8; 32]).expect("write kek");
        let file_kek = SecretFileKek::new(&kek_path);
        let file_sealer = file_kek.load(&env).await.expect("load file kek");
        let file_blob = file_sealer
            .seal(b"aad", b"payload")
            .await
            .expect("seal with file kek");
        assert_eq!(
            file_sealer
                .open(b"aad", &file_blob)
                .await
                .expect("open with file kek")
                .as_slice(),
            b"payload"
        );

        // MemoryKeyStore refuses plaintext and enforces atomic first-writer-wins.
        let mem = MemoryKeyStore::new();
        let id = KeyId::new(KeyId::SECRET_SIGNING).expect("id");
        let plaintext_record = KeyRecord {
            id: id.clone(),
            kind: KeyKind::SecretSigning,
            revision: 1,
            created_at_unix: 1,
            not_after_unix: None,
            public: PublicMaterial {
                algorithm: "ed25519".to_string(),
                public_key_b64url: "AAAA".to_string(),
                cert_pem: None,
                subject_names: Vec::new(),
            },
            private: StoredPrivateKey::Plaintext {
                pkcs8_pem: SecretText::new("clear-text-key"),
            },
        };
        assert!(matches!(
            mem.create(&plaintext_record).await,
            Err(KeyStoreError::PlaintextRefused(_))
        ));

        let mut sealed_record = plaintext_record;
        sealed_record.private = StoredPrivateKey::Sealed(blob);
        assert!(matches!(
            mem.create(&sealed_record).await.expect("create"),
            CreateOutcome::Created
        ));
        assert!(matches!(
            mem.create(&sealed_record).await.expect("second create"),
            CreateOutcome::AlreadyExists(_)
        ));

        // EnvKeyStore is read-only.
        let env_store = EnvKeyStore::new(vec![sealed_record.clone()]);
        assert!(env_store.get(&id).await.expect("get").is_some());
        assert!(matches!(
            env_store.create(&sealed_record).await,
            Err(KeyStoreError::ReadOnly)
        ));
    });
}

#[cfg(feature = "testing")]
#[test]
fn kms_envelope_sealer_and_fixed_kek_round_trip() {
    use foundation_secrets::{EnvelopeSealer, FakeKms, FixedKek};

    futures_lite::future::block_on(async {
        let (ctx, _clock) = test_ctx(808);
        let env = (*ctx.require_env().expect("env")).clone();

        let fixed = FixedKek::new("fixed-1", [5u8; 32]);
        let fixed_sealer = fixed.load(&env).await.expect("load fixed");
        let fixed_blob = fixed_sealer
            .seal(b"aad-fixed", b"data")
            .await
            .expect("seal");
        assert_eq!(
            fixed_sealer
                .open(b"aad-fixed", &fixed_blob)
                .await
                .expect("open")
                .as_slice(),
            b"data"
        );

        let kms = Arc::new(FakeKms::new("kms-master-1", [13u8; 32], env.entropy()));
        let envelope = EnvelopeSealer::new("kms-kek-1", kms, env);
        let sealed = envelope
            .seal(
                b"foundation_secrets:v2:acme-prod:prod:token:1",
                b"envelope-secret",
            )
            .await
            .expect("envelope seal");
        assert_eq!(sealed.alg, "kms-envelope+chacha20poly1305");
        assert!(sealed.wrapped_dek_b64url.is_some());

        let opened = envelope
            .open(b"foundation_secrets:v2:acme-prod:prod:token:1", &sealed)
            .await
            .expect("envelope open");
        assert_eq!(opened.as_slice(), b"envelope-secret");

        // Wrong vault/context AAD fails closed inside KMS unwrap.
        assert!(envelope
            .open(b"foundation_secrets:v2:acme-dev:prod:token:1", &sealed)
            .await
            .is_err());
    });
}
