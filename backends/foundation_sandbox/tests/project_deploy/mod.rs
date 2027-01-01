//! Run one deployment contract on both native record backends.
//!
//! [Task recovery guide](../../docs/guides/local/how-to-recover-a-sandbox-task.md)

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use async_trait::async_trait;
use foundation_context::Ctx;
use foundation_sandbox::project_deploy::{
    DeploymentCredentials, DeploymentDefinition, DeploymentKey, DeploymentRegistry,
    DeploymentUpdate, DurableObjectLocationHint, PartialProviderResources, ProjectDeploymentError,
    ProjectDeploymentProvider, ProjectDeploymentService, ProviderFailure, ProviderResources,
    RegistryError, VerifiedDeployment,
};
use foundation_sandbox::shared::Secret;

const ACCOUNT: &str = "a0123456789abcdef0123456789abcde";
const TEST_SECRET: &str = "the-secret-value";

struct Credentials;

#[async_trait]
impl DeploymentCredentials<Secret> for Credentials {
    async fn for_account(&self, account_id: &str) -> Result<Secret, ProjectDeploymentError> {
        assert_eq!(account_id, ACCOUNT);
        Ok(Secret::new(TEST_SECRET))
    }
}

struct Provider<'a> {
    registry: &'a dyn DeploymentRegistry,
    calls: AtomicUsize,
    fail: AtomicBool,
}

#[async_trait]
impl ProjectDeploymentProvider for Provider<'_> {
    type Plan = &'static str;
    type Credential = Secret;

    async fn reconcile(
        &self,
        _ctx: &Ctx,
        definition: &DeploymentDefinition,
        plan: Self::Plan,
        credential: Self::Credential,
    ) -> Result<VerifiedDeployment, ProviderFailure> {
        assert_eq!(credential.expose(), TEST_SECRET);
        assert_eq!(definition.plan_ref, plan);
        assert!(matches!(
            self.registry.acquire(&definition.key).await,
            Err(RegistryError::Busy)
        ));
        let independent = if definition.key.name() == "preview" {
            key("production")
        } else {
            key("preview")
        };
        let other = self.registry.acquire(&independent).await.unwrap();
        drop(other);
        let attempt = self.calls.fetch_add(1, Ordering::SeqCst);
        let resources = ProviderResources {
            worker_id: definition.worker_name.clone(),
            container_id: format!("application-{}", definition.container_name),
            deployment_id: Some(format!("release-{attempt}")),
        };
        if self.fail.swap(false, Ordering::SeqCst) {
            return Err(ProviderFailure {
                stage: "verify Worker",
                diagnostic: None,
                partial: Some(PartialProviderResources {
                    worker_id: Some(resources.worker_id),
                    container_id: Some(resources.container_id),
                    deployment_id: resources.deployment_id,
                    inspection_failed: false,
                }),
            });
        }
        Ok(VerifiedDeployment {
            worker_address: format!("https://{}.example.workers.dev", definition.worker_name),
            resources,
        })
    }
}

fn key(name: &str) -> DeploymentKey {
    DeploymentKey::new("project", name).unwrap()
}

fn definition(name: &str) -> DeploymentDefinition {
    DeploymentDefinition {
        key: key(name),
        account_id: ACCOUNT.to_string(),
        worker_name: format!("project-{name}"),
        container_name: format!("application-{name}"),
        plan_ref: "deploy/plan.toml".to_string(),
        durable_object_location_hint: (name == "preview")
            .then_some(DurableObjectLocationHint::ApacSe),
    }
}

#[test]
fn validates_documented_location_hints() {
    for code in [
        "wnam", "enam", "sam", "weur", "eeur", "apac", "apac-ne", "apac-se", "oc", "afr", "me",
    ] {
        let hint = code.parse::<DurableObjectLocationHint>().unwrap();
        assert_eq!(hint.as_str(), code);
        assert_eq!(serde_json::to_value(hint).unwrap(), code);
    }
    assert!(matches!(
        "unsupported".parse::<DurableObjectLocationHint>(),
        Err(RegistryError::InvalidDefinition {
            field: "durable_object_location_hint"
        })
    ));
    let mut document = serde_json::to_value(definition("preview")).unwrap();
    document["durable_object_location_hint"] = serde_json::json!("unsupported");
    assert!(serde_json::from_value::<DeploymentDefinition>(document).is_err());
}

async fn register_targets(
    service: &ProjectDeploymentService<'_, Provider<'_>>,
    registry: &dyn DeploymentRegistry,
) {
    for name in ["production", "preview"] {
        let registered = service.register(definition(name)).await.unwrap();
        assert_eq!(registered.revision, 1);
        assert!(registered.confirmed.is_none());
        assert_eq!(
            registry.read(&key(name)).await.unwrap().definition,
            definition(name)
        );
    }
}

async fn registry_contract(ctx: &Ctx, registry: &dyn DeploymentRegistry) {
    let provider = Provider {
        registry,
        calls: AtomicUsize::new(0),
        fail: AtomicBool::new(false),
    };
    let service = ProjectDeploymentService::new(registry, &provider);
    let preview = key("preview");
    let production = key("production");
    assert_eq!(
        service.read(&preview).await.unwrap_err(),
        RegistryError::Missing
    );
    register_targets(&service, registry).await;
    assert_eq!(provider.calls.load(Ordering::SeqCst), 0);
    assert_eq!(
        service.confirmed_address(&preview).await.unwrap_err(),
        RegistryError::Unconfirmed
    );
    assert_eq!(
        service.register(definition("preview")).await.unwrap_err(),
        RegistryError::Duplicate
    );
    assert_eq!(service.list("other-project").await.unwrap().len(), 0);
    let listed = service.list("project").await.unwrap();
    assert_eq!(listed[0].definition.key, preview);
    assert_eq!(listed[1].definition.key, production);
    assert!(!serde_json::to_string(&listed)
        .unwrap()
        .contains(TEST_SECRET));

    let plan = "deploy/plan.toml";
    let first = service
        .deploy(ctx, &preview, 1, plan, &Credentials)
        .await
        .unwrap();
    let saved = service
        .deploy(ctx, &production, 1, plan, &Credentials)
        .await
        .unwrap();
    assert_ne!(first.confirmed, saved.confirmed);
    assert_eq!(first.revision, 2);
    assert_eq!(
        service.confirmed_address(&preview).await.unwrap(),
        first.confirmed.as_ref().unwrap().provider.worker_address
    );

    provider.fail.store(true, Ordering::SeqCst);
    let failure = service
        .deploy(ctx, &preview, 2, plan, &Credentials)
        .await
        .unwrap_err();
    let ProjectDeploymentError::Provider(failure) = failure else {
        panic!("expected a provider failure, got {failure}");
    };
    assert_eq!(
        failure.partial.unwrap().worker_id,
        Some(first.definition.worker_name.clone())
    );
    assert_eq!(service.read(&preview).await.unwrap(), first);

    let retry = service
        .deploy(ctx, &preview, 2, plan, &Credentials)
        .await
        .unwrap();
    assert_eq!(retry.revision, 3);
    let retry_state = retry.confirmed.as_ref().unwrap();
    assert_eq!(
        retry_state.provider.resources.container_id,
        first
            .confirmed
            .as_ref()
            .unwrap()
            .provider
            .resources
            .container_id
    );
    assert_eq!(service.read(&production).await.unwrap(), saved);

    let mut revised = retry.definition.clone();
    revised.plan_ref = "deploy/plan-v2.toml".to_string();
    let updated = registry
        .compare_update(&preview, 3, DeploymentUpdate::Definition(revised.clone()))
        .await
        .unwrap();
    assert_eq!(updated.definition, revised);
    assert_eq!(updated.definition_revision, 4);
    assert_eq!(updated.confirmed, retry.confirmed);
    assert_eq!(
        registry
            .compare_update(
                &preview,
                3,
                DeploymentUpdate::Definition(definition("preview"))
            )
            .await
            .unwrap_err(),
        RegistryError::Conflict {
            expected: 3,
            actual: 4
        }
    );
    assert_eq!(service.read(&preview).await.unwrap().definition, revised);
}

#[cfg(feature = "deployment-registry-files")]
mod files {
    use std::path::PathBuf;

    use foundation_nativeapis::native::vfs::NativeFs;
    use foundation_sandbox::project_deploy::{setup_project, FileRegistry};
    use foundation_sandbox::shared::ids::SandboxId;

    use super::{registry_contract, Ctx, DeploymentRegistry, TEST_SECRET};

    struct ProjectDir(PathBuf);

    impl Drop for ProjectDir {
        fn drop(&mut self) {
            std::fs::remove_dir_all(&self.0).expect("remove the test project");
        }
    }

    #[test]
    fn the_file_registry_keeps_confirmed_state_after_an_interrupted_write() {
        crate::pool::block_on(async {
            let ctx = Ctx::host();
            let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
                .join(format!("project-deploy-{}", SandboxId::generate(&ctx)));
            std::fs::create_dir_all(&path).unwrap();
            let project = ProjectDir(path);
            let registry =
                FileRegistry::new(&ctx, "project", NativeFs::new(&project.0).unwrap()).unwrap();
            let filesystem = NativeFs::new(&project.0).unwrap();
            let initial = setup_project(&filesystem, "project", None).await.unwrap();
            assert!(initial.created.contains(&"src/tasks/deploy.rs".into()));
            let task = project.0.join("src/tasks/deploy.rs");
            let original = std::fs::read_to_string(&task).unwrap();
            let edited = format!("{original}\n// Project edit.\n");
            std::fs::write(&task, &edited).unwrap();
            let repeat = setup_project(&filesystem, "project", None).await.unwrap();
            assert_eq!(repeat.created.len(), 0);
            assert_eq!(std::fs::read_to_string(task).unwrap(), edited);
            registry_contract(&ctx, &registry).await;

            let key = super::key("preview");
            let before = registry.read(&key).await.unwrap();
            let preview = project.0.join("deploy/cf/sandboxes/preview");
            std::fs::write(preview.join(".interrupted-state.toml.tmp"), "half = [").unwrap();
            assert_eq!(registry.read(&key).await.unwrap(), before);
            for name in ["deployment.toml", "state.toml"] {
                let content = std::fs::read_to_string(preview.join(name)).unwrap();
                assert!(!content.contains(TEST_SECRET));
            }
            let second =
                FileRegistry::new(&ctx, "project", NativeFs::new(&project.0).unwrap()).unwrap();
            let first_guard = registry.acquire(&key).await.unwrap();
            assert!(matches!(
                second.acquire(&key).await,
                Err(super::RegistryError::Busy)
            ));
            drop(first_guard);
            assert!(second.acquire(&key).await.is_ok());
        });
    }
}

#[cfg(feature = "deployment-registry-db-tests")]
#[test]
fn the_database_registry_exercises_the_same_operations_through_sqlite() {
    use std::sync::Arc;

    use foundation_db::SqliteDoSql;
    use foundation_sandbox::project_deploy::DatabaseRegistry;

    crate::pool::block_on(async {
        let ctx = Ctx::host();
        let sql = Arc::new(SqliteDoSql::in_memory(ctx.clone()).await.unwrap());
        let registry = DatabaseRegistry::open(sql.clone()).await.unwrap();
        registry_contract(&ctx, &registry).await;
        let reopened = DatabaseRegistry::open(sql).await.unwrap();
        assert_eq!(
            reopened.read(&key("preview")).await.unwrap(),
            registry.read(&key("preview")).await.unwrap()
        );
    });
}

#[test]
fn deployment_keys_reject_unsafe_file_names() {
    for bad in [
        ".",
        "..",
        "../outside",
        "/absolute",
        "with\\slash",
        "Prod",
        "aux",
        "com1",
    ] {
        assert!(DeploymentKey::new("project", bad).is_err(), "{bad}");
        assert!(DeploymentKey::new(bad, "preview").is_err(), "{bad}");
    }
}

#[cfg(feature = "deployment-registry-files")]
mod storage;

#[cfg(feature = "deployment-project-task")]
#[test]
fn generated_project_task_history_records_safe_intent_before_application() {
    use foundation_nativeapis::native::vfs::NativeFs;
    use foundation_sandbox::host_client::FileHostRegistry;
    use foundation_sandbox::native::task_history::TaskStore;
    use foundation_sandbox::project_deploy::FileRegistry;
    use foundation_sandbox::shared::host::{HostConfig, SandboxHost};
    use foundation_sandbox::shared::limits::SandboxLimits;
    use foundation_sandbox::shared::task_history::{
        TaskCaller, TaskEvidence, TaskOperation, TaskScope, TaskState, TaskStep,
    };

    crate::pool::block_on(async {
        let ctx = Ctx::host();
        let root = tempfile::tempdir_in(env!("CARGO_MANIFEST_DIR")).unwrap();
        let files = NativeFs::for_host(root.path()).unwrap();
        let registry_root = root.path().join("registry");
        let project_root = root.path().join("project");
        std::fs::create_dir(&project_root).unwrap();
        ctx.store(files);
        ctx.store(SandboxHost::native(HostConfig {
            registry_dir: registry_root.clone(),
            ..HostConfig::default()
        }));
        let registry =
            FileRegistry::new(&ctx, "project", NativeFs::new(&project_root).unwrap()).unwrap();
        registry
            .create(DeploymentDefinition {
                plan_ref: "private-plan-reference".into(),
                ..definition("preview")
            })
            .await
            .unwrap();
        run_project_with_rejected_plan(&ctx, &project_root).await;

        let files = NativeFs::new(&registry_root).unwrap();
        let local = FileHostRegistry::new(&ctx, files.clone())
            .local_identity(&ctx)
            .await
            .unwrap();
        let scope = TaskScope {
            plane: local,
            personal: None,
            caller: TaskCaller::Local,
        };
        let store = TaskStore::new(&ctx, files, &SandboxLimits::default());
        let records = store.list(&scope).await.unwrap();
        let [record] = records.as_slice() else {
            panic!("one project task is saved");
        };
        assert_eq!(record.descriptor.operation, TaskOperation::Provision);
        assert_eq!(record.state, TaskState::Failed);
        assert_eq!(record.client_events[0].step, TaskStep::RecordIntent);
        assert_eq!(
            record.client_events[1].evidence,
            Some(TaskEvidence::ProjectRevision {
                project: "project".into(),
                deployment: "preview".into(),
                account: ACCOUNT.into(),
                revision: 1,
            })
        );
        let text = serde_json::to_string(record).unwrap();
        for private in [
            "private-plan-reference",
            "private project input",
            "private-token-path",
        ] {
            assert!(!text.contains(private));
        }
    });
}

#[cfg(feature = "deployment-project-task")]
async fn run_project_with_rejected_plan(ctx: &Ctx, project_root: &std::path::Path) {
    use foundation_sandbox::project_deploy::tasks::project_task_set;
    use foundation_tasks::{TaskError, TaskRunner};

    let mut runner = TaskRunner::new(ctx.clone(), Vec::new());
    runner
        .register(
            project_task_set("project", |_| {
                Err(TaskError::operation(std::io::Error::other(
                    "private project input",
                )))
            })
            .unwrap(),
        )
        .unwrap();
    let arguments = runner
        .root_command()
        .try_get_matches_from([
            "project",
            "tasks",
            "deploy",
            "preview",
            "--project-root",
            project_root.to_str().unwrap(),
            "--guest-image",
            "test-image",
            "--token-file",
            "private-token-path",
        ])
        .unwrap();
    let parsed = arguments
        .subcommand_matches("tasks")
        .unwrap()
        .subcommand_matches("deploy")
        .unwrap()
        .clone();
    runner
        .run_direct_matches(&["tasks", "deploy"], parsed)
        .await
        .unwrap_err();
}
