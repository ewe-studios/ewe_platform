//! Prove that persistent deployment records and files have the same owner.

use super::{definition, key, Ctx, DeploymentRegistry, DeploymentUpdate, RegistryError, ACCOUNT};
use foundation_nativeapis::native::vfs::NativeFs;
use foundation_sandbox::{
    project_deploy::storage::{DeploymentManager, DeploymentStore, DeploymentStoreProvider},
    shared::personal_host::PersonalHostKey,
};

fn host(owner: &str) -> PersonalHostKey {
    PersonalHostKey::new(ACCOUNT, owner, "dev").unwrap()
}

fn manager(
    ctx: &Ctx,
    path: &std::path::Path,
    identity: &PersonalHostKey,
    client: bool,
) -> DeploymentManager {
    let root = NativeFs::new(path).unwrap();
    if client {
        DeploymentManager::client(ctx, "project", root, identity.clone())
    } else {
        DeploymentManager::control_plane(ctx, "project", root, identity.clone())
    }
    .unwrap()
}

// WHY: Two clients can select identical domain keys and file names.
// WHAT: Recreate both roles and read the original record and file for each identity.
#[test]
fn fresh_managers_reopen_only_their_bound_records_and_files() {
    crate::pool::block_on(async {
        let ctx = Ctx::host();
        let root = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
        let alice = host("alice@example.test");
        let cases = [
            (alice.clone(), true),
            (host("bob@example.test"), true),
            (
                PersonalHostKey::new("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb", alice.owner(), "dev")
                    .unwrap(),
                true,
            ),
            (
                PersonalHostKey::new(ACCOUNT, alice.owner(), "prod").unwrap(),
                true,
            ),
            (alice, false),
        ];
        for (index, (identity, client)) in cases.iter().enumerate() {
            let provider = manager(&ctx, root.path(), identity, *client);
            assert!(matches!(
                provider.open(identity.clone()).await,
                Err(RegistryError::Missing)
            ));
            let pair = provider.initialize().await.unwrap();
            let mut record = definition("web");
            record.account_id = identity.account().to_owned();
            record.worker_name = format!("worker-{index}");
            pair.repository().create(record).await.unwrap();
            pair.files()
                .create_directory_tree_async("projects/web".into(), 0o700)
                .await
                .unwrap();
            pair.files()
                .write_path_async(
                    "projects/web/config.toml".into(),
                    index.to_string().into_bytes(),
                )
                .await
                .unwrap();
        }
        {
            let provider = manager(&ctx, root.path(), &cases[0].0, true);
            let pair = provider.initialize().await.unwrap();
            let mut update = definition("web");
            update.worker_name = "worker-updated".into();
            pair.repository()
                .compare_update(&key("web"), 1, DeploymentUpdate::Definition(update))
                .await
                .unwrap();
            pair.files()
                .write_path_async("projects/web/config.toml".into(), b"updated".to_vec())
                .await
                .unwrap();
        }
        for (index, (identity, client)) in cases.iter().enumerate() {
            let provider = manager(&ctx, root.path(), identity, *client);
            let pair = provider.open(identity.clone()).await.unwrap();
            assert_eq!(pair.key(), identity);
            let record = pair.repository().read(&key("web")).await.unwrap();
            let value = if index == 0 {
                String::from("updated")
            } else {
                index.to_string()
            };
            assert_eq!(record.definition.worker_name, format!("worker-{value}"));
            assert_eq!(
                pair.files()
                    .read_file_prefix_async("projects/web/config.toml".into(), 10)
                    .await
                    .unwrap(),
                value.as_bytes()
            );
            assert!(pair
                .files()
                .read_file_prefix_async("../repository/.binding".into(), 10)
                .await
                .is_err());
        }
    });
}

// WHY: A provider must reject a foreign requested key before opening any directory.
// WHAT: Check both a fresh root and a root with two valid stores.
#[test]
fn foreign_key_and_unsafe_project_never_select_a_store() {
    crate::pool::block_on(async {
        let ctx = Ctx::host();
        let root = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
        let alice = host("alice@example.test");
        let bob = host("bob@example.test");
        let provider = manager(&ctx, root.path(), &alice, true);
        assert!(DeploymentManager::client(
            &ctx,
            "../other",
            NativeFs::new(root.path()).unwrap(),
            alice.clone()
        )
        .is_err());
        assert!(matches!(
            provider.open(bob.clone()).await,
            Err(RegistryError::Missing)
        ));
        assert_eq!(std::fs::read_dir(root.path()).unwrap().count(), 0);
        provider.initialize().await.unwrap();
        manager(&ctx, root.path(), &bob, true)
            .initialize()
            .await
            .unwrap();
        assert!(matches!(
            provider.open(bob).await,
            Err(RegistryError::Missing)
        ));
    });
}

// WHY: Partial restore can pair a valid repository with another owner's files.
// WHAT: Swap each half, remove it and revoke its marker. Neither open path may repair it.
#[test]
fn swapped_missing_and_revoked_halves_fail_closed() {
    crate::pool::block_on(async {
        let ctx = Ctx::host();
        for half in ["files", "repository"] {
            let root = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
            let alice = host("alice@example.test");
            let bob = host("bob@example.test");
            for identity in [&alice, &bob] {
                let pair = manager(&ctx, root.path(), identity, true)
                    .initialize()
                    .await
                    .unwrap();
                pair.repository().create(definition("web")).await.unwrap();
                pair.files()
                    .write_path_async("marker".into(), identity.owner().as_bytes().to_vec())
                    .await
                    .unwrap();
            }
            let base = root.path().join("personal-deployments/client/project");
            let a = base.join(alice.digest()).join(half);
            let b = base.join(bob.digest()).join(half);
            let saved = root.path().join("saved");
            let provider = manager(&ctx, root.path(), &alice, true);
            std::fs::rename(&a, &saved).unwrap();
            assert!(provider.open(alice.clone()).await.is_err());
            assert!(provider.initialize().await.is_err());
            assert!(!a.exists());
            #[cfg(unix)]
            {
                std::os::unix::fs::symlink(&b, &a).unwrap();
                assert!(provider.open(alice.clone()).await.is_err());
                std::fs::remove_file(&a).unwrap();
            }
            std::fs::rename(&b, &a).unwrap();
            assert!(matches!(
                provider.open(alice.clone()).await,
                Err(RegistryError::Storage)
            ));
            assert!(provider.initialize().await.is_err());
            std::fs::rename(&a, &b).unwrap();
            std::fs::rename(&saved, &a).unwrap();
            let other = manager(&ctx, root.path(), &bob, true)
                .open(bob.clone())
                .await
                .unwrap();
            assert_eq!(
                other.repository().read(&key("web")).await.unwrap().revision,
                1
            );
            assert_eq!(
                other
                    .files()
                    .read_file_prefix_async("marker".into(), 64)
                    .await
                    .unwrap(),
                bob.owner().as_bytes()
            );
            std::fs::remove_file(a.join(".binding")).unwrap();
            assert!(provider.open(alice.clone()).await.is_err());
            assert!(provider.initialize().await.is_err());
            assert!(!a.join(".binding").exists());
        }
    });
}

// WHY: Matching digests alone cannot prove that a saved owner matches the verified key.
// WHAT: Keep the original digest and binding size. Replace each identity field independently.
#[test]
fn matching_digest_cannot_hide_another_identity_in_either_half() {
    crate::pool::block_on(async {
        let ctx = Ctx::host();
        let root = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
        let alice = host("alice@example.test");
        manager(&ctx, root.path(), &alice, true)
            .initialize()
            .await
            .unwrap();
        let pair = root
            .path()
            .join("personal-deployments/client/project")
            .join(alice.digest());
        for half in ["files", "repository"] {
            let marker = pair.join(half).join(".binding");
            let saved = std::fs::read_to_string(&marker).unwrap();
            for (current, foreign) in [
                ("client", "clinic"),
                ("project", "another"),
                (
                    half,
                    if half == "files" {
                        "other"
                    } else {
                        "wrong-half"
                    },
                ),
                (alice.owner(), "carol@example.test"),
                (alice.account(), "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"),
                (alice.name(), "lab"),
                (r#""version":2"#, r#""version":1"#),
            ] {
                let edited = saved.replace(current, foreign);
                assert_ne!(saved, edited);
                assert_eq!(saved.len(), edited.len());
                assert!(edited.contains(&alice.digest()));
                std::fs::write(&marker, &edited).unwrap();
                let provider = manager(&ctx, root.path(), &alice, true);
                assert!(matches!(
                    provider.open(alice.clone()).await,
                    Err(RegistryError::Storage)
                ));
                assert!(matches!(
                    provider.initialize().await,
                    Err(RegistryError::Storage)
                ));
                assert_eq!(std::fs::read_to_string(&marker).unwrap(), edited);
            }
            std::fs::write(&marker, saved).unwrap();
            manager(&ctx, root.path(), &alice, true)
                .open(alice.clone())
                .await
                .unwrap();
        }
    });
}

// WHY: The client and execution host use separate storage for one verified key.
// WHAT: Verify a large transfer, a short transfer, and staging cleanup on native files.
/// [Deploy a workload to a named host](../../docs/guides/hosts/how-to-deploy-a-remote-workload.md).
#[cfg(feature = "workload-delivery")]
#[test]
fn paired_native_staging_bounds_and_cleans_large_uploads() {
    use crate::workload_receive::{check_bounded_paired_upload, context};

    crate::pool::block_on(async {
        let root = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
        let identity = host("alice@example.test");
        let ctx = context();
        let client = manager(&ctx, root.path(), &identity, true)
            .initialize()
            .await
            .unwrap();
        let plane = manager(&ctx, root.path(), &identity, false)
            .initialize()
            .await
            .unwrap();
        check_bounded_paired_upload(
            &ctx,
            client.files(),
            std::sync::Arc::new(plane.files().clone()),
        )
        .await;
    });
}

// WHY: The host must reject an oversized upload before it reads or stages data.
// WHAT: Lower the limit below a stored archive size, then reopen both deployment stores.
/// [Deploy a workload to a named host](../../docs/guides/hosts/how-to-deploy-a-remote-workload.md).
#[cfg(feature = "workload-delivery")]
#[test]
fn paired_native_staging_rejects_over_limit_uploads_without_residue() {
    use crate::workload_receive::{context, reject_over_limit_paired_upload};

    crate::pool::block_on(async {
        let root = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
        let identity = host("alice@example.test");
        let ctx = context();
        {
            let client = manager(&ctx, root.path(), &identity, true)
                .initialize()
                .await
                .unwrap();
            let plane = manager(&ctx, root.path(), &identity, false)
                .initialize()
                .await
                .unwrap();
            for (pair, existing) in [(&client, "client"), (&plane, "host")] {
                let mut record = definition("web");
                record.worker_name = existing.into();
                pair.repository().create(record).await.unwrap();
                pair.files()
                    .write_path_async("retained".into(), existing.as_bytes().to_vec())
                    .await
                    .unwrap();
            }
            reject_over_limit_paired_upload(
                &ctx,
                client.files(),
                std::sync::Arc::new(plane.files().clone()),
            )
            .await;
        }
        let ctx = context();
        for (client, existing) in [(true, "client"), (false, "host")] {
            let pair = manager(&ctx, root.path(), &identity, client)
                .open(identity.clone())
                .await
                .unwrap();
            let record = pair.repository().read(&key("web")).await.unwrap();
            assert_eq!(record.revision, 1);
            assert_eq!(record.definition.worker_name, existing);
            assert_eq!(
                pair.files()
                    .read_file_prefix_async("retained".into(), 64)
                    .await
                    .unwrap(),
                existing.as_bytes()
            );
        }
    });
}

// WHY: A failed upload must leave the last verified records and files available after restart.
// WHAT: Reject incomplete and corrupt uploads in the control plane. Reopen both roles independently.
#[cfg(feature = "workload-delivery")]
#[test]
fn failed_transfers_preserve_control_plane_records_and_files_across_restart() {
    use crate::workload_receive::{context, reject_damaged_uploads};

    crate::pool::block_on(async {
        let root = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
        let identity = host("alice@example.test");
        {
            let ctx = context();
            let client = manager(&ctx, root.path(), &identity, true)
                .initialize()
                .await
                .unwrap();
            client.repository().create(definition("web")).await.unwrap();
            client
                .files()
                .write_path_async("retained".into(), b"client".to_vec())
                .await
                .unwrap();
            let plane = manager(&ctx, root.path(), &identity, false)
                .initialize()
                .await
                .unwrap();
            for name in ["web", "worker"] {
                let mut record = definition(name);
                record.worker_name = format!("plane-{name}");
                plane.repository().create(record).await.unwrap();
            }
            reject_damaged_uploads(
                &ctx,
                std::sync::Arc::new(plane.files().clone()),
                &[".binding", "retained"],
            )
            .await;
        }
        for (client, expected_file, prefix) in [
            (true, "client", "project"),
            (false, "old deployment", "plane"),
        ] {
            let ctx = context();
            let pair = manager(&ctx, root.path(), &identity, client)
                .open(identity.clone())
                .await
                .unwrap();
            assert_eq!(
                pair.files()
                    .read_file_prefix_async("retained".into(), 64)
                    .await
                    .unwrap(),
                expected_file.as_bytes()
            );
            for name in ["web", "worker"] {
                let result = pair.repository().read(&key(name)).await;
                if client && name == "worker" {
                    assert!(matches!(result, Err(RegistryError::Missing)));
                    continue;
                }
                let record = result.unwrap();
                assert_eq!(record.revision, 1);
                assert_eq!(record.definition.worker_name, format!("{prefix}-{name}"));
            }
        }
    });
}

// WHY: An interrupted publication must never make a partial pair available.
// WHAT: Restart with a staged directory, a foreign role and a truncated binding in each half.
#[test]
fn control_plane_rejects_unpublished_pairs_and_incomplete_or_client_bindings() {
    crate::pool::block_on(async {
        let root = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
        let identity = host("alice@example.test");
        for client in [true, false] {
            let pair = manager(&Ctx::host(), root.path(), &identity, client)
                .initialize()
                .await
                .unwrap();
            pair.repository().create(definition("web")).await.unwrap();
            pair.files()
                .write_path_async("retained".into(), b"verified".to_vec())
                .await
                .unwrap();
        }
        let base = root.path().join("personal-deployments");
        let plane = base.join("control-plane/project").join(identity.digest());
        let client = base.join("client/project").join(identity.digest());
        let stage = plane.with_file_name(".stage-000000000001");
        std::fs::rename(&plane, &stage).unwrap();
        let restart = || manager(&Ctx::host(), root.path(), &identity, false);
        assert!(matches!(
            restart().open(identity.clone()).await,
            Err(RegistryError::Missing)
        ));
        assert!(!plane.exists());
        std::fs::rename(stage, &plane).unwrap();
        for half in ["repository", "files"] {
            let marker = plane.join(half).join(".binding");
            let saved = std::fs::read(&marker).unwrap();
            let foreign = std::fs::read(client.join(half).join(".binding")).unwrap();
            for invalid in [foreign.as_slice(), &saved[..saved.len() - 1], &[]] {
                std::fs::write(&marker, invalid).unwrap();
                assert!(matches!(
                    restart().open(identity.clone()).await,
                    Err(RegistryError::Storage)
                ));
                assert!(matches!(
                    restart().initialize().await,
                    Err(RegistryError::Storage)
                ));
                assert_eq!(std::fs::read(&marker).unwrap(), invalid);
            }
            std::fs::write(marker, saved).unwrap();
        }
        let pair = restart().open(identity).await.unwrap();
        assert_eq!(
            pair.repository().read(&key("web")).await.unwrap().revision,
            1
        );
        assert_eq!(
            pair.files()
                .read_file_prefix_async("retained".into(), 64)
                .await
                .unwrap(),
            b"verified"
        );
    });
}
