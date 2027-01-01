//! Verify the pinned Wrangler build through the real product adapter.

use std::num::NonZeroUsize;
use std::path::PathBuf;

use foundation_context::Ctx;
use foundation_core::valtron::block_on_future;
use foundation_deployment_cloudflare::deploy::wrangler::WranglerOutputLimits;
use foundation_deployment_cloudflare::deploy::{
    CommandOutput, CommandRunner, CommandSpec, DeployError, DeployFuture, DeploymentPlan,
    FoundationCloudflareDeployer, WorkerDeployment, WorkerModuleKind,
};
use foundation_nativeapis::native::vfs::NativeFs;
use foundation_sandbox::host_client::HostIdentity;
use foundation_sandbox::project_deploy::workload_build::{
    prepare_ewe_project, prepare_wrangler_project, PreparedWorkloadModules,
};
use foundation_sandbox::shared::guest_deploy::WorkloadMember;
use foundation_sandbox::shared::ids::SlaveName;
use foundation_sandbox::shared::sandboxfile::WorkerBase;
use foundation_sandbox::shared::worker_workload::WorkerPublicationTarget;
use futures::TryStreamExt as _;
use sha2::{Digest, Sha256};

struct LocalWrangler;

impl CommandRunner for LocalWrangler {
    fn run(&self, spec: CommandSpec) -> DeployFuture<'_, Result<CommandOutput, DeployError>> {
        assert!(spec.stdin.is_none());
        let mut child = std::process::Command::new(spec.program);
        if let Some(cwd) = spec.cwd {
            child.current_dir(cwd);
        }
        let output = child
            .args(spec.args)
            .env("WRANGLER_SEND_METRICS", "false")
            .output()
            .unwrap();
        Box::pin(std::future::ready(Ok(CommandOutput {
            code: output.status.code().unwrap(),
            stdout: String::from_utf8(output.stdout).unwrap(),
            stderr: String::from_utf8(output.stderr).unwrap(),
        })))
    }
}

#[test]
fn real_prepared_worker_build_preserves_javascript_and_wasm_modules() {
    let Some(root) = std::env::var_os("EWE_WORKER_BUILD_FIXTURES") else {
        assert_ne!(
            std::env::var("EWE_WORKER_BUILD_REQUIRED").as_deref(),
            Ok("1")
        );
        return;
    };
    let root = PathBuf::from(root);
    let _pool = foundation_core::valtron::initialize_pool(67, Some(2));
    block_on_future(async move {
        let ctx = Ctx::host();
        ctx.store(NativeFs::for_host(&root).unwrap());
        let plan = DeploymentPlan {
            worker: WorkerDeployment {
                name: "ewe-ordinary-prepared-build".into(),
                main: "index.js".into(),
                compatibility_date: "2026-05-12".into(),
                cpu_ms: None,
            },
            bindings: Vec::new(),
            migrations: Vec::new(),
            containers: Vec::new(),
            routes: Vec::new(),
            secrets: Vec::new(),
        };
        let invalid = prepare_wrangler_project(
            &ctx,
            &LocalWrangler,
            &root.join("js"),
            &root,
            &plan,
            "0.0.0",
            WranglerOutputLimits::default(),
        )
        .await;
        assert!(matches!(invalid, Err(DeployError::Build { .. })));
        for (input, count) in [("js", 1), ("js-wasm", 2)] {
            let prepared = prepare_wrangler_project(
                &ctx,
                &LocalWrangler,
                &root.join(input),
                &root,
                &plan,
                "4.170.0",
                WranglerOutputLimits::default(),
            )
            .await
            .unwrap();
            assert_eq!(prepared.bundle.modules.len(), count);
            let recipe = b"FROM Cloudflare/wrangler:4.170.0";
            let described = prepared
                .describe(
                    &NativeFs::for_host(&root).unwrap(),
                    WorkerPublicationTarget {
                        project: "a".repeat(64).parse::<HostIdentity>().unwrap(),
                        name: "prepared-example".parse::<SlaveName>().unwrap(),
                        tool: WorkerBase::Wrangler("4.170.0".into()),
                    },
                    "b".repeat(64),
                    recipe,
                    WranglerOutputLimits::default(),
                )
                .await
                .unwrap();
            let manifest = described.manifest;
            assert_eq!(
                manifest.sandboxfile_sha256,
                format!("{:x}", Sha256::digest(recipe))
            );
            for (module, file) in manifest.modules.iter().zip(&prepared.bundle.modules) {
                let bytes = std::fs::read(&file.path).unwrap();
                assert_eq!(module.artifact.length, bytes.len() as u64);
                assert_eq!(
                    module.artifact.sha256,
                    format!("{:x}", Sha256::digest(bytes))
                );
                assert_eq!(module.content_type, file.kind.content_type());
            }
            if count == 2 {
                let wasm = prepared
                    .bundle
                    .modules
                    .iter()
                    .find(|module| module.kind == WorkerModuleKind::Wasm)
                    .unwrap();
                assert_eq!(std::fs::read(&wasm.path).unwrap(), b"\0asm\x01\0\0\0");
            }
            verify_module_stream(
                prepared,
                &NativeFs::for_host(&root).unwrap(),
                described.archive,
            )
            .await;
        }
    });
}

async fn verify_module_stream(
    prepared: PreparedWorkloadModules,
    files: &NativeFs,
    archive: WorkloadMember,
) {
    let expected = prepared
        .bundle
        .modules
        .iter()
        .flat_map(|module| std::fs::read(&module.path).unwrap())
        .collect::<Vec<_>>();
    let mut bytes = prepared.bytes(files, NonZeroUsize::new(3).unwrap());
    let private = prepared.bundle.modules[0]
        .path
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf();
    drop(prepared);
    assert!(private.exists());
    let mut streamed = Vec::new();
    while let Some(part) = bytes.try_next().await.unwrap() {
        assert!(part.len() <= 3);
        streamed.extend(part);
    }
    assert_eq!(streamed, expected);
    assert_eq!(archive.length, streamed.len() as u64);
    assert_eq!(archive.sha256, format!("{:x}", Sha256::digest(streamed)));
    drop(bytes);
    assert!(!private.exists());
}

#[test]
fn real_ewe_worker_preparation_uses_locked_rust_build() {
    let Some(root) = std::env::var_os("EWE_RUST_WORKER_BUILD_FIXTURE") else {
        assert_ne!(
            std::env::var("EWE_RUST_WORKER_BUILD_REQUIRED").as_deref(),
            Ok("1")
        );
        return;
    };
    let root = PathBuf::from(root);
    let _pool = foundation_core::valtron::initialize_pool(67, Some(2));
    block_on_future(async move {
        let ctx = Ctx::host();
        let files = NativeFs::for_host(&root).unwrap();
        ctx.store(files.clone());
        let plan = DeploymentPlan {
            worker: WorkerDeployment {
                name: "ewe-ordinary-prepared-rust".into(),
                main: "build/worker/shim.mjs".into(),
                compatibility_date: "2026-05-12".into(),
                cpu_ms: None,
            },
            bindings: Vec::new(),
            migrations: Vec::new(),
            containers: Vec::new(),
            routes: Vec::new(),
            secrets: Vec::new(),
        };
        let bad = prepare_ewe_project(
            &ctx,
            &LocalWrangler,
            &root,
            &root,
            &plan,
            "0.0.0",
            WranglerOutputLimits::default(),
        )
        .await;
        assert!(matches!(bad, Err(DeployError::Build { .. })));
        let version = FoundationCloudflareDeployer::VERSION;
        let prepared = prepare_ewe_project(
            &ctx,
            &LocalWrangler,
            &root,
            &root,
            &plan,
            version,
            WranglerOutputLimits::default(),
        )
        .await
        .unwrap();
        let recipe = format!("FROM ewe/Cloudflare:{version}");
        let target = WorkerPublicationTarget {
            project: "a".repeat(64).parse().unwrap(),
            name: "prepared-rust".parse().unwrap(),
            tool: WorkerBase::Ewe(version.into()),
        };
        let manifest = prepared
            .describe(
                &files,
                target,
                "b".repeat(64),
                recipe.as_bytes(),
                WranglerOutputLimits::default(),
            )
            .await
            .unwrap()
            .manifest;
        assert_eq!(manifest.main_module, "worker/shim.mjs");
        assert!(manifest
            .modules
            .iter()
            .any(|module| module.content_type == "application/wasm"));
        assert_eq!(
            manifest.sandboxfile_sha256,
            format!("{:x}", Sha256::digest(recipe))
        );
    });
}

#[test]
#[cfg(feature = "workload-client")]
fn real_project_snapshot_builds_both_worker_selectors() {
    use foundation_sandbox::project_deploy::workload_build::build_project_worker;
    use foundation_sandbox::shared::limits::SandboxLimits;
    use std::sync::Arc;

    let Some(root) = std::env::var_os("EWE_WORKER_SNAPSHOT_FIXTURES") else {
        assert_ne!(
            std::env::var("EWE_WORKER_SNAPSHOT_REQUIRED").as_deref(),
            Ok("1")
        );
        return;
    };
    let root = PathBuf::from(root);
    let _pool = foundation_core::valtron::initialize_pool(67, Some(2));
    block_on_future(async move {
        let ctx = Ctx::host();
        ctx.store(NativeFs::for_host(&root).unwrap());
        let tools = [
            ("js", WorkerBase::Wrangler("4.170.0".into())),
            (
                "ewe",
                WorkerBase::Ewe(FoundationCloudflareDeployer::VERSION.into()),
            ),
        ];
        for (selector, tool) in tools {
            let project = root.join(selector);
            let target = WorkerPublicationTarget {
                project: "a".repeat(64).parse().unwrap(),
                name: "project-snapshot".parse().unwrap(),
                tool,
            };
            let prepared = build_project_worker(
                &ctx,
                Arc::new(LocalWrangler),
                &project,
                &root,
                target,
                SandboxLimits::default(),
            )
            .await
            .unwrap();
            let bytes = prepared
                .bytes
                .try_collect::<Vec<_>>()
                .await
                .unwrap()
                .concat();
            assert_eq!(prepared.archive.length, bytes.len() as u64);
            assert_eq!(
                prepared.archive.sha256,
                format!("{:x}", Sha256::digest(bytes))
            );
            assert_eq!(prepared.manifest.source_sha256.len(), 64);
            assert_eq!(prepared.manifest.name.as_str(), "project-snapshot");
        }
    });
}

#[cfg(feature = "workload-client")]
struct FakeWorkerBuild;

#[cfg(feature = "workload-client")]
impl CommandRunner for FakeWorkerBuild {
    fn run(&self, spec: CommandSpec) -> DeployFuture<'_, Result<CommandOutput, DeployError>> {
        assert_eq!(spec.program, "worker-build");
        let cwd = spec.cwd.expect("worker-build cwd");
        let out_dir = cwd.join("build").join("worker");
        std::fs::create_dir_all(&out_dir).unwrap();
        std::fs::write(out_dir.join("shim.mjs"), b"export default {};").unwrap();
        std::fs::write(out_dir.join("index_bg.wasm"), b"\0asm\x01\0\0\0").unwrap();
        Box::pin(std::future::ready(Ok(CommandOutput {
            code: 0,
            stdout: String::new(),
            stderr: String::new(),
        })))
    }
}

#[test]
#[cfg(feature = "workload-client")]
fn project_snapshot_forwards_durable_object_bindings_and_migrations() {
    use foundation_deployment_cloudflare::deploy::{validate, Binding, DoMigration};
    use foundation_sandbox::project_deploy::workload_build::build_project_worker;
    use foundation_sandbox::shared::limits::SandboxLimits;
    use std::sync::Arc;

    let _pool = foundation_core::valtron::initialize_pool(67, Some(2));
    block_on_future(async move {
        let root = tempfile::tempdir().unwrap();
        let project = root.path().join("project");
        let staging = root.path().join("staging");
        std::fs::create_dir_all(&project).unwrap();
        std::fs::create_dir_all(&staging).unwrap();

        let version = FoundationCloudflareDeployer::VERSION;
        std::fs::write(
            project.join("Sandboxfile"),
            format!("FROM ewe/Cloudflare:{version}\n"),
        )
        .unwrap();
        std::fs::write(
            project.join("wrangler.toml"),
            r#"name = "cf-promise"
main = "build/worker/shim.mjs"
compatibility_date = "2025-05-01"

[[durable_objects.bindings]]
name = "PROMISE_SERVER"
class_name = "PromiseServerDo"

[[durable_objects.bindings]]
name = "PROMISE_WORKERS"
class_name = "PromiseWorkerDo"

[[migrations]]
tag = "v1"
new_sqlite_classes = ["PromiseServerDo", "PromiseWorkerDo"]
"#,
        )
        .unwrap();

        let ctx = Ctx::host();
        ctx.store(NativeFs::for_host(root.path()).unwrap());
        let target = WorkerPublicationTarget {
            project: "a".repeat(64).parse().unwrap(),
            name: "cf-promise".parse().unwrap(),
            tool: WorkerBase::Ewe(version.into()),
        };

        let prepared = build_project_worker(
            &ctx,
            Arc::new(FakeWorkerBuild),
            &project,
            &staging,
            target,
            SandboxLimits::default(),
        )
        .await
        .expect("build_project_worker succeeds with DO bindings and migrations");

        let expected_bindings = vec![
            Binding::DurableObject {
                name: "PROMISE_SERVER".into(),
                class_name: "PromiseServerDo".into(),
            },
            Binding::DurableObject {
                name: "PROMISE_WORKERS".into(),
                class_name: "PromiseWorkerDo".into(),
            },
        ];
        let expected_migrations = vec![DoMigration {
            tag: "v1".into(),
            new_sqlite_classes: vec!["PromiseServerDo".into(), "PromiseWorkerDo".into()],
            renamed_classes: Vec::new(),
        }];

        assert_eq!(prepared.modules.bindings(), expected_bindings.as_slice());
        assert_eq!(
            prepared.modules.migrations(),
            expected_migrations.as_slice()
        );

        let plan = DeploymentPlan {
            worker: WorkerDeployment {
                name: "cf-promise".into(),
                main: prepared.manifest.main_module.clone().into(),
                compatibility_date: "2025-05-01".into(),
                cpu_ms: None,
            },
            bindings: prepared.modules.bindings().to_vec(),
            migrations: prepared.modules.migrations().to_vec(),
            containers: Vec::new(),
            routes: Vec::new(),
            secrets: Vec::new(),
        };
        validate(&plan).expect("forwarded DeploymentPlan passes Cloudflare validation");
    });
}

#[test]
#[cfg(feature = "workload-client")]
fn project_snapshot_builds_inline_ewe_cloudflare_without_wrangler_toml() {
    use foundation_deployment_cloudflare::deploy::{validate, Binding, DoMigration};
    use foundation_sandbox::project_deploy::workload_build::build_project_worker;
    use foundation_sandbox::shared::limits::SandboxLimits;
    use std::sync::Arc;

    let _pool = foundation_core::valtron::initialize_pool(67, Some(2));
    block_on_future(async move {
        let root = tempfile::tempdir().unwrap();
        let project = root.path().join("project");
        let staging = root.path().join("staging");
        std::fs::create_dir_all(&project).unwrap();
        std::fs::create_dir_all(&staging).unwrap();

        let version = FoundationCloudflareDeployer::VERSION;
        std::fs::write(
            project.join("Sandboxfile"),
            format!(
                "FROM ewe/Cloudflare:{version}\n\
COMPATIBILITY_DATE 2025-05-01\n\
MAIN build/worker/shim.mjs\n\
BIND DO PROMISE_SERVER PromiseServerDo\n\
BIND DO PROMISE_WORKERS PromiseWorkerDo\n\
MIGRATE v1 sqlite PromiseServerDo PromiseWorkerDo\n"
            ),
        )
        .unwrap();

        let ctx = Ctx::host();
        ctx.store(NativeFs::for_host(root.path()).unwrap());
        let target = WorkerPublicationTarget {
            project: "a".repeat(64).parse().unwrap(),
            name: "cf-promise".parse().unwrap(),
            tool: WorkerBase::Ewe(version.into()),
        };

        let prepared = build_project_worker(
            &ctx,
            Arc::new(FakeWorkerBuild),
            &project,
            &staging,
            target,
            SandboxLimits::default(),
        )
        .await
        .expect("inline ewe/Cloudflare build succeeds without wrangler.toml");

        let expected_bindings = vec![
            Binding::DurableObject {
                name: "PROMISE_SERVER".into(),
                class_name: "PromiseServerDo".into(),
            },
            Binding::DurableObject {
                name: "PROMISE_WORKERS".into(),
                class_name: "PromiseWorkerDo".into(),
            },
        ];
        let expected_migrations = vec![DoMigration {
            tag: "v1".into(),
            new_sqlite_classes: vec!["PromiseServerDo".into(), "PromiseWorkerDo".into()],
            renamed_classes: Vec::new(),
        }];

        assert_eq!(prepared.modules.bindings(), expected_bindings.as_slice());
        assert_eq!(
            prepared.modules.migrations(),
            expected_migrations.as_slice()
        );

        let plan = DeploymentPlan {
            worker: WorkerDeployment {
                name: "cf-promise".into(),
                main: prepared.manifest.main_module.clone().into(),
                compatibility_date: "2025-05-01".into(),
                cpu_ms: None,
            },
            bindings: prepared.modules.bindings().to_vec(),
            migrations: prepared.modules.migrations().to_vec(),
            containers: Vec::new(),
            routes: Vec::new(),
            secrets: Vec::new(),
        };
        validate(&plan).expect("inline DeploymentPlan passes Cloudflare validation");
    });
}

#[test]
#[cfg(feature = "workload-client")]
fn project_snapshot_builds_ewe_cloudflare_from_config_file_without_wrangler_toml() {
    use foundation_deployment_cloudflare::deploy::{validate, Binding, DoMigration};
    use foundation_sandbox::project_deploy::workload_build::build_project_worker;
    use foundation_sandbox::shared::limits::SandboxLimits;
    use std::sync::Arc;

    let _pool = foundation_core::valtron::initialize_pool(67, Some(2));
    block_on_future(async move {
        let root = tempfile::tempdir().unwrap();
        let project = root.path().join("project");
        let staging = root.path().join("staging");
        std::fs::create_dir_all(&project).unwrap();
        std::fs::create_dir_all(&staging).unwrap();

        let version = FoundationCloudflareDeployer::VERSION;
        std::fs::write(
            project.join("Sandboxfile"),
            format!("FROM ewe/Cloudflare:{version}\nCONFIG cloudflare.toml\n"),
        )
        .unwrap();
        std::fs::write(
            project.join("cloudflare.toml"),
            r#"main = "build/worker/shim.mjs"
compatibility_date = "2025-05-01"

[[bindings]]
durable_object = { name = "PROMISE_SERVER", class_name = "PromiseServerDo" }

[[bindings]]
durable_object = { name = "PROMISE_WORKERS", class_name = "PromiseWorkerDo" }

[[migrations]]
tag = "v1"
new_sqlite_classes = ["PromiseServerDo", "PromiseWorkerDo"]
"#,
        )
        .unwrap();

        let ctx = Ctx::host();
        ctx.store(NativeFs::for_host(root.path()).unwrap());
        let target = WorkerPublicationTarget {
            project: "a".repeat(64).parse().unwrap(),
            name: "cf-promise".parse().unwrap(),
            tool: WorkerBase::Ewe(version.into()),
        };

        let prepared = build_project_worker(
            &ctx,
            Arc::new(FakeWorkerBuild),
            &project,
            &staging,
            target,
            SandboxLimits::default(),
        )
        .await
        .expect("CONFIG cloudflare.toml build succeeds without wrangler.toml");

        let expected_bindings = vec![
            Binding::DurableObject {
                name: "PROMISE_SERVER".into(),
                class_name: "PromiseServerDo".into(),
            },
            Binding::DurableObject {
                name: "PROMISE_WORKERS".into(),
                class_name: "PromiseWorkerDo".into(),
            },
        ];
        let expected_migrations = vec![DoMigration {
            tag: "v1".into(),
            new_sqlite_classes: vec!["PromiseServerDo".into(), "PromiseWorkerDo".into()],
            renamed_classes: Vec::new(),
        }];

        assert_eq!(prepared.modules.bindings(), expected_bindings.as_slice());
        assert_eq!(
            prepared.modules.migrations(),
            expected_migrations.as_slice()
        );

        let plan = DeploymentPlan {
            worker: WorkerDeployment {
                name: "cf-promise".into(),
                main: prepared.manifest.main_module.clone().into(),
                compatibility_date: "2025-05-01".into(),
                cpu_ms: None,
            },
            bindings: prepared.modules.bindings().to_vec(),
            migrations: prepared.modules.migrations().to_vec(),
            containers: Vec::new(),
            routes: Vec::new(),
            secrets: Vec::new(),
        };
        validate(&plan).expect("config-file DeploymentPlan passes Cloudflare validation");
    });
}

#[test]
#[cfg(feature = "workload-client")]
fn project_snapshot_rejects_incomplete_ewe_cloudflare_configuration() {
    use foundation_sandbox::project_deploy::workload_build::build_project_worker;
    use foundation_sandbox::shared::limits::SandboxLimits;
    use std::sync::Arc;

    let _pool = foundation_core::valtron::initialize_pool(67, Some(2));
    block_on_future(async move {
        let version = FoundationCloudflareDeployer::VERSION;
        for (recipe, expected) in [
            (
                format!("FROM ewe/Cloudflare:{version}\n"),
                "requires CONFIG <path> or inline MAIN and COMPATIBILITY_DATE",
            ),
            (
                format!("FROM ewe/Cloudflare:{version}\nMAIN build/worker/shim.mjs\n"),
                "requires COMPATIBILITY_DATE",
            ),
            (
                format!("FROM ewe/Cloudflare:{version}\nCOMPATIBILITY_DATE 2025-05-01\n"),
                "requires MAIN",
            ),
        ] {
            let root = tempfile::tempdir().unwrap();
            let project = root.path().join("project");
            let staging = root.path().join("staging");
            std::fs::create_dir_all(&project).unwrap();
            std::fs::create_dir_all(&staging).unwrap();
            std::fs::write(project.join("Sandboxfile"), &recipe).unwrap();

            let ctx = Ctx::host();
            ctx.store(NativeFs::for_host(root.path()).unwrap());
            let target = WorkerPublicationTarget {
                project: "a".repeat(64).parse().unwrap(),
                name: "cf-promise".parse().unwrap(),
                tool: WorkerBase::Ewe(version.into()),
            };

            let Err(error) = build_project_worker(
                &ctx,
                Arc::new(FakeWorkerBuild),
                &project,
                &staging,
                target,
                SandboxLimits::default(),
            )
            .await
            else {
                panic!("expected build_project_worker to fail for `{recipe}`");
            };
            assert!(
                error.to_string().contains(expected),
                "unexpected error for `{recipe}`: {error}"
            );
        }
    });
}

#[test]
#[cfg(feature = "workload-client")]
fn project_snapshot_forwards_send_email_bindings_from_wrangler_toml() {
    use foundation_deployment_cloudflare::deploy::{validate, Binding};
    use foundation_sandbox::project_deploy::workload_build::build_project_worker;
    use foundation_sandbox::shared::limits::SandboxLimits;
    use std::sync::Arc;

    let _pool = foundation_core::valtron::initialize_pool(67, Some(2));
    block_on_future(async move {
        let root = tempfile::tempdir().unwrap();
        let project = root.path().join("project");
        let staging = root.path().join("staging");
        std::fs::create_dir_all(&project).unwrap();
        std::fs::create_dir_all(&staging).unwrap();

        let version = FoundationCloudflareDeployer::VERSION;
        std::fs::write(
            project.join("Sandboxfile"),
            format!("FROM ewe/Cloudflare:{version}\n"),
        )
        .unwrap();
        std::fs::write(
            project.join("wrangler.toml"),
            r#"name = "cf-login-app"
main = "build/worker/shim.mjs"
compatibility_date = "2026-05-12"

[[send_email]]
name = "SEND_EMAIL"

[[send_email]]
name = "ALERT_EMAIL"
destination_address = "alerts@example.com"

[[send_email]]
name = "TEAM_EMAIL"
allowed_destination_addresses = ["alice@example.com", "bob@example.com"]
"#,
        )
        .unwrap();

        let ctx = Ctx::host();
        ctx.store(NativeFs::for_host(root.path()).unwrap());
        let target = WorkerPublicationTarget {
            project: "a".repeat(64).parse().unwrap(),
            name: "cf-login-app".parse().unwrap(),
            tool: WorkerBase::Ewe(version.into()),
        };

        let prepared = build_project_worker(
            &ctx,
            Arc::new(FakeWorkerBuild),
            &project,
            &staging,
            target,
            SandboxLimits::default(),
        )
        .await
        .expect("build_project_worker succeeds with wrangler.toml send_email bindings");

        let expected_bindings = vec![
            Binding::SendEmail {
                name: "SEND_EMAIL".into(),
                destination_address: None,
                allowed_destination_addresses: Vec::new(),
            },
            Binding::SendEmail {
                name: "ALERT_EMAIL".into(),
                destination_address: Some("alerts@example.com".into()),
                allowed_destination_addresses: Vec::new(),
            },
            Binding::SendEmail {
                name: "TEAM_EMAIL".into(),
                destination_address: None,
                allowed_destination_addresses: vec![
                    "alice@example.com".into(),
                    "bob@example.com".into(),
                ],
            },
        ];
        assert_eq!(prepared.modules.bindings(), expected_bindings.as_slice());

        let plan = DeploymentPlan {
            worker: WorkerDeployment {
                name: "cf-login-app".into(),
                main: prepared.manifest.main_module.clone().into(),
                compatibility_date: "2026-05-12".into(),
                cpu_ms: None,
            },
            bindings: prepared.modules.bindings().to_vec(),
            migrations: prepared.modules.migrations().to_vec(),
            containers: Vec::new(),
            routes: Vec::new(),
            secrets: Vec::new(),
        };
        validate(&plan).expect("forwarded send_email DeploymentPlan passes validation");
    });
}

#[test]
#[cfg(feature = "workload-client")]
fn project_snapshot_forwards_send_email_bindings_from_inline_sandboxfile() {
    use foundation_deployment_cloudflare::deploy::{validate, Binding};
    use foundation_sandbox::project_deploy::workload_build::build_project_worker;
    use foundation_sandbox::shared::limits::SandboxLimits;
    use std::sync::Arc;

    let _pool = foundation_core::valtron::initialize_pool(67, Some(2));
    block_on_future(async move {
        let version = FoundationCloudflareDeployer::VERSION;
        let root = tempfile::tempdir().unwrap();
        let project = root.path().join("project");
        let staging = root.path().join("staging");
        std::fs::create_dir_all(&project).unwrap();
        std::fs::create_dir_all(&staging).unwrap();
        std::fs::write(
            project.join("Sandboxfile"),
            format!(
                "FROM ewe/Cloudflare:{version}\n\
COMPATIBILITY_DATE 2026-05-12\n\
MAIN build/worker/shim.mjs\n\
BIND SEND_EMAIL SEND_EMAIL\n\
BIND SEND_EMAIL ALERT_EMAIL alerts@example.com\n\
BIND SEND_EMAIL TEAM_EMAIL alice@example.com bob@example.com\n"
            ),
        )
        .unwrap();

        let ctx = Ctx::host();
        ctx.store(NativeFs::for_host(root.path()).unwrap());
        let target = WorkerPublicationTarget {
            project: "a".repeat(64).parse().unwrap(),
            name: "cf-login-inline".parse().unwrap(),
            tool: WorkerBase::Ewe(version.into()),
        };
        let prepared = build_project_worker(
            &ctx,
            Arc::new(FakeWorkerBuild),
            &project,
            &staging,
            target,
            SandboxLimits::default(),
        )
        .await
        .expect("inline BIND SEND_EMAIL build succeeds");
        assert_eq!(
            prepared.modules.bindings(),
            &[
                Binding::SendEmail {
                    name: "SEND_EMAIL".into(),
                    destination_address: None,
                    allowed_destination_addresses: Vec::new(),
                },
                Binding::SendEmail {
                    name: "ALERT_EMAIL".into(),
                    destination_address: Some("alerts@example.com".into()),
                    allowed_destination_addresses: Vec::new(),
                },
                Binding::SendEmail {
                    name: "TEAM_EMAIL".into(),
                    destination_address: None,
                    allowed_destination_addresses: vec![
                        "alice@example.com".into(),
                        "bob@example.com".into(),
                    ],
                },
            ]
        );
        let plan = DeploymentPlan {
            worker: WorkerDeployment {
                name: "cf-login-inline".into(),
                main: prepared.manifest.main_module.clone().into(),
                compatibility_date: "2026-05-12".into(),
                cpu_ms: None,
            },
            bindings: prepared.modules.bindings().to_vec(),
            migrations: prepared.modules.migrations().to_vec(),
            containers: Vec::new(),
            routes: Vec::new(),
            secrets: Vec::new(),
        };
        validate(&plan).expect("inline send_email DeploymentPlan passes validation");
    });
}

#[test]
#[cfg(feature = "workload-client")]
fn project_snapshot_forwards_send_email_bindings_from_config_file() {
    use foundation_deployment_cloudflare::deploy::Binding;
    use foundation_sandbox::project_deploy::workload_build::build_project_worker;
    use foundation_sandbox::shared::limits::SandboxLimits;
    use std::sync::Arc;

    let _pool = foundation_core::valtron::initialize_pool(67, Some(2));
    block_on_future(async move {
        let version = FoundationCloudflareDeployer::VERSION;
        let root = tempfile::tempdir().unwrap();
        let project = root.path().join("project");
        let staging = root.path().join("staging");
        std::fs::create_dir_all(&project).unwrap();
        std::fs::create_dir_all(&staging).unwrap();
        std::fs::write(
            project.join("Sandboxfile"),
            format!("FROM ewe/Cloudflare:{version}\nCONFIG cloudflare.toml\n"),
        )
        .unwrap();
        std::fs::write(
            project.join("cloudflare.toml"),
            r#"main = "build/worker/shim.mjs"
compatibility_date = "2026-05-12"

[[bindings]]
send_email = { name = "SEND_EMAIL" }

[[send_email]]
name = "ALERT_EMAIL"
destination_address = "alerts@example.com"
"#,
        )
        .unwrap();

        let ctx = Ctx::host();
        ctx.store(NativeFs::for_host(root.path()).unwrap());
        let target = WorkerPublicationTarget {
            project: "a".repeat(64).parse().unwrap(),
            name: "cf-login-config".parse().unwrap(),
            tool: WorkerBase::Ewe(version.into()),
        };
        let prepared = build_project_worker(
            &ctx,
            Arc::new(FakeWorkerBuild),
            &project,
            &staging,
            target,
            SandboxLimits::default(),
        )
        .await
        .expect("CONFIG cloudflare.toml send_email build succeeds");
        assert_eq!(
            prepared.modules.bindings(),
            &[
                Binding::SendEmail {
                    name: "SEND_EMAIL".into(),
                    destination_address: None,
                    allowed_destination_addresses: Vec::new(),
                },
                Binding::SendEmail {
                    name: "ALERT_EMAIL".into(),
                    destination_address: Some("alerts@example.com".into()),
                    allowed_destination_addresses: Vec::new(),
                },
            ]
        );
    });
}

#[test]
#[cfg(feature = "workload-client")]
fn project_snapshot_rejects_conflicting_send_email_destinations() {
    use foundation_sandbox::project_deploy::workload_build::build_project_worker;
    use foundation_sandbox::shared::limits::SandboxLimits;
    use std::sync::Arc;

    let _pool = foundation_core::valtron::initialize_pool(67, Some(2));
    block_on_future(async move {
        let version = FoundationCloudflareDeployer::VERSION;
        let root = tempfile::tempdir().unwrap();
        let project = root.path().join("project");
        let staging = root.path().join("staging");
        std::fs::create_dir_all(&project).unwrap();
        std::fs::create_dir_all(&staging).unwrap();
        std::fs::write(
            project.join("Sandboxfile"),
            format!("FROM ewe/Cloudflare:{version}\n"),
        )
        .unwrap();
        std::fs::write(
            project.join("wrangler.toml"),
            r#"name = "cf-bad-email"
main = "build/worker/shim.mjs"
compatibility_date = "2026-05-12"

[[send_email]]
name = "BAD_EMAIL"
destination_address = "one@example.com"
allowed_destination_addresses = ["two@example.com"]
"#,
        )
        .unwrap();

        let ctx = Ctx::host();
        ctx.store(NativeFs::for_host(root.path()).unwrap());
        let target = WorkerPublicationTarget {
            project: "a".repeat(64).parse().unwrap(),
            name: "cf-bad-email".parse().unwrap(),
            tool: WorkerBase::Ewe(version.into()),
        };
        let error = build_project_worker(
            &ctx,
            Arc::new(FakeWorkerBuild),
            &project,
            &staging,
            target,
            SandboxLimits::default(),
        )
        .await
        .err()
        .expect("invalid send_email config must be rejected");
        assert!(
            error.to_string().contains("cannot set both"),
            "unexpected error: {error}"
        );
    });
}

#[test]
#[cfg(feature = "workload-client")]
fn project_snapshot_forwards_wrangler_vars_as_sorted_plain_text_bindings() {
    use foundation_deployment_cloudflare::deploy::{validate, Binding};
    use foundation_sandbox::project_deploy::workload_build::build_project_worker;
    use foundation_sandbox::shared::limits::SandboxLimits;
    use std::sync::Arc;

    let _pool = foundation_core::valtron::initialize_pool(67, Some(2));
    block_on_future(async move {
        let root = tempfile::tempdir().unwrap();
        let project = root.path().join("project");
        let staging = root.path().join("staging");
        std::fs::create_dir_all(&project).unwrap();
        std::fs::create_dir_all(&staging).unwrap();

        let version = FoundationCloudflareDeployer::VERSION;
        std::fs::write(
            project.join("Sandboxfile"),
            format!("FROM ewe/Cloudflare:{version}\n"),
        )
        .unwrap();
        std::fs::write(
            project.join("wrangler.toml"),
            r#"name = "vars-example"
main = "build/worker/shim.mjs"
compatibility_date = "2026-05-12"

[[durable_objects.bindings]]
name = "STATE"
class_name = "StateDo"

[[migrations]]
tag = "v1"
new_sqlite_classes = ["StateDo"]

[vars]
ZETA = "last"
ALLOWED_EMAILS = "owner@example.com,guest@example.com"
MAX_RETRIES = 3
ENABLE_STREAMING = true
RATIO = 1.5
"#,
        )
        .unwrap();

        let ctx = Ctx::host();
        ctx.store(NativeFs::for_host(root.path()).unwrap());
        let target = WorkerPublicationTarget {
            project: "a".repeat(64).parse().unwrap(),
            name: "vars-example".parse().unwrap(),
            tool: WorkerBase::Ewe(version.into()),
        };

        let prepared = build_project_worker(
            &ctx,
            Arc::new(FakeWorkerBuild),
            &project,
            &staging,
            target,
            SandboxLimits::default(),
        )
        .await
        .expect("build_project_worker forwards [vars] and DO bindings");

        let expected = vec![
            Binding::DurableObject {
                name: "STATE".into(),
                class_name: "StateDo".into(),
            },
            Binding::PlainText {
                name: "ALLOWED_EMAILS".into(),
                value: "owner@example.com,guest@example.com".into(),
            },
            Binding::PlainText {
                name: "ENABLE_STREAMING".into(),
                value: "true".into(),
            },
            Binding::PlainText {
                name: "MAX_RETRIES".into(),
                value: "3".into(),
            },
            Binding::PlainText {
                name: "RATIO".into(),
                value: "1.5".into(),
            },
            Binding::PlainText {
                name: "ZETA".into(),
                value: "last".into(),
            },
        ];
        assert_eq!(prepared.modules.bindings(), expected.as_slice());

        let plan = DeploymentPlan {
            worker: WorkerDeployment {
                name: "vars-example".into(),
                main: prepared.manifest.main_module.clone().into(),
                compatibility_date: "2026-05-12".into(),
                cpu_ms: None,
            },
            bindings: prepared.modules.bindings().to_vec(),
            migrations: prepared.modules.migrations().to_vec(),
            containers: Vec::new(),
            routes: Vec::new(),
            secrets: Vec::new(),
        };
        validate(&plan).expect("plan with [vars] and DO bindings is valid");
    });
}

#[test]
#[cfg(feature = "workload-client")]
fn project_snapshot_rejects_invalid_wrangler_vars() {
    use foundation_sandbox::project_deploy::workload_build::build_project_worker;
    use foundation_sandbox::shared::limits::SandboxLimits;
    use std::sync::Arc;

    let _pool = foundation_core::valtron::initialize_pool(67, Some(2));
    block_on_future(async move {
        let version = FoundationCloudflareDeployer::VERSION;
        for (name, wrangler_toml) in [
            (
                "empty key",
                r#"main = "build/worker/shim.mjs"
compatibility_date = "2026-05-12"
[vars]
"" = "value"
"#,
            ),
            (
                "whitespace key",
                r#"main = "build/worker/shim.mjs"
compatibility_date = "2026-05-12"
[vars]
" KEY " = "value"
"#,
            ),
            (
                "non-scalar table value",
                r#"main = "build/worker/shim.mjs"
compatibility_date = "2026-05-12"
[vars]
NESTED = { a = "b" }
"#,
            ),
            (
                "duplicate DO and var binding name",
                r#"main = "build/worker/shim.mjs"
compatibility_date = "2026-05-12"
[[durable_objects.bindings]]
name = "SHARED"
class_name = "SharedDo"
[[migrations]]
tag = "v1"
new_sqlite_classes = ["SharedDo"]
[vars]
SHARED = "clash"
"#,
            ),
        ] {
            let root = tempfile::tempdir().unwrap();
            let project = root.path().join("project");
            let staging = root.path().join("staging");
            std::fs::create_dir_all(&project).unwrap();
            std::fs::create_dir_all(&staging).unwrap();
            std::fs::write(
                project.join("Sandboxfile"),
                format!("FROM ewe/Cloudflare:{version}\n"),
            )
            .unwrap();
            std::fs::write(project.join("wrangler.toml"), wrangler_toml).unwrap();

            let ctx = Ctx::host();
            ctx.store(NativeFs::for_host(root.path()).unwrap());
            let target = WorkerPublicationTarget {
                project: "a".repeat(64).parse().unwrap(),
                name: "vars-bad".parse().unwrap(),
                tool: WorkerBase::Ewe(version.into()),
            };

            let result = build_project_worker(
                &ctx,
                Arc::new(FakeWorkerBuild),
                &project,
                &staging,
                target,
                SandboxLimits::default(),
            )
            .await;
            assert!(
                matches!(result, Err(DeployError::InvalidPlan { .. })),
                "case `{name}` should fail with InvalidPlan"
            );
        }
    });
}

#[test]
#[cfg(feature = "workload-client")]
fn project_snapshot_forwards_d1_and_service_bindings_from_wrangler_toml() {
    use foundation_deployment_cloudflare::deploy::{validate, Binding};
    use foundation_sandbox::project_deploy::workload_build::build_project_worker;
    use foundation_sandbox::shared::limits::SandboxLimits;
    use std::sync::Arc;

    let _pool = foundation_core::valtron::initialize_pool(67, Some(2));
    block_on_future(async move {
        let version = FoundationCloudflareDeployer::VERSION;
        let root = tempfile::tempdir().unwrap();
        let project = root.path().join("project");
        let staging = root.path().join("staging");
        std::fs::create_dir_all(&project).unwrap();
        std::fs::create_dir_all(&staging).unwrap();
        std::fs::write(
            project.join("Sandboxfile"),
            format!("FROM ewe/Cloudflare:{version}\n"),
        )
        .unwrap();
        std::fs::write(
            project.join("wrangler.toml"),
            r#"name = "auth-web-ui"
main = "build/worker/shim.mjs"
compatibility_date = "2026-05-12"

[[d1_databases]]
binding = "AUTH_DB"
database_name = "auth-core-prod"
database_id = "11111111-2222-3333-4444-555555555555"

[[services]]
binding = "AUTH_CORE"
service = "foundation-auth-core"
environment = "production"

[[services]]
binding = "SECRETS_VAULT"
service = "foundation-secrets-worker"
"#,
        )
        .unwrap();

        let ctx = Ctx::host();
        ctx.store(NativeFs::for_host(root.path()).unwrap());
        let target = WorkerPublicationTarget {
            project: "a".repeat(64).parse().unwrap(),
            name: "auth-web-ui".parse().unwrap(),
            tool: WorkerBase::Ewe(version.into()),
        };
        let prepared = build_project_worker(
            &ctx,
            Arc::new(FakeWorkerBuild),
            &project,
            &staging,
            target,
            SandboxLimits::default(),
        )
        .await
        .expect("wrangler.toml D1 and service bindings build succeeds");
        assert_eq!(
            prepared.modules.bindings(),
            &[
                Binding::D1 {
                    name: "AUTH_DB".into(),
                    database_id: "11111111-2222-3333-4444-555555555555".into(),
                },
                Binding::Service {
                    name: "AUTH_CORE".into(),
                    service: "foundation-auth-core".into(),
                },
                Binding::Service {
                    name: "SECRETS_VAULT".into(),
                    service: "foundation-secrets-worker".into(),
                },
            ]
        );
        let plan = DeploymentPlan {
            worker: WorkerDeployment {
                name: "auth-web-ui".into(),
                main: prepared.manifest.main_module.clone().into(),
                compatibility_date: "2026-05-12".into(),
                cpu_ms: None,
            },
            bindings: prepared.modules.bindings().to_vec(),
            migrations: prepared.modules.migrations().to_vec(),
            containers: Vec::new(),
            routes: Vec::new(),
            secrets: Vec::new(),
        };
        validate(&plan).expect("plan with D1 and service bindings passes validation");
    });
}

#[test]
#[cfg(feature = "workload-client")]
fn project_snapshot_forwards_d1_and_service_bindings_from_inline_sandboxfile() {
    use foundation_deployment_cloudflare::deploy::{validate, Binding};
    use foundation_sandbox::project_deploy::workload_build::build_project_worker;
    use foundation_sandbox::shared::limits::SandboxLimits;
    use foundation_sandbox::shared::sandboxfile::Sandboxfile;
    use std::sync::Arc;

    let _pool = foundation_core::valtron::initialize_pool(67, Some(2));
    block_on_future(async move {
        let version = FoundationCloudflareDeployer::VERSION;
        let source = format!(
            "FROM ewe/Cloudflare:{version}\n\
COMPATIBILITY_DATE 2026-05-12\n\
MAIN build/worker/shim.mjs\n\
BIND D1 AUTH_DB 11111111-2222-3333-4444-555555555555\n\
BIND SERVICE AUTH_CORE foundation-auth-core\n"
        );
        let parsed = Sandboxfile::parse(&source).expect("inline BIND D1 and BIND SERVICE parse");
        assert_eq!(parsed.print(), source);

        let root = tempfile::tempdir().unwrap();
        let project = root.path().join("project");
        let staging = root.path().join("staging");
        std::fs::create_dir_all(&project).unwrap();
        std::fs::create_dir_all(&staging).unwrap();
        std::fs::write(project.join("Sandboxfile"), &source).unwrap();

        let ctx = Ctx::host();
        ctx.store(NativeFs::for_host(root.path()).unwrap());
        let target = WorkerPublicationTarget {
            project: "a".repeat(64).parse().unwrap(),
            name: "auth-inline".parse().unwrap(),
            tool: WorkerBase::Ewe(version.into()),
        };
        let prepared = build_project_worker(
            &ctx,
            Arc::new(FakeWorkerBuild),
            &project,
            &staging,
            target,
            SandboxLimits::default(),
        )
        .await
        .expect("inline BIND D1 and BIND SERVICE build succeeds");
        assert_eq!(
            prepared.modules.bindings(),
            &[
                Binding::D1 {
                    name: "AUTH_DB".into(),
                    database_id: "11111111-2222-3333-4444-555555555555".into(),
                },
                Binding::Service {
                    name: "AUTH_CORE".into(),
                    service: "foundation-auth-core".into(),
                },
            ]
        );
        let plan = DeploymentPlan {
            worker: WorkerDeployment {
                name: "auth-inline".into(),
                main: prepared.manifest.main_module.clone().into(),
                compatibility_date: "2026-05-12".into(),
                cpu_ms: None,
            },
            bindings: prepared.modules.bindings().to_vec(),
            migrations: prepared.modules.migrations().to_vec(),
            containers: Vec::new(),
            routes: Vec::new(),
            secrets: Vec::new(),
        };
        validate(&plan).expect("inline D1 and service DeploymentPlan passes validation");
    });
}

#[test]
#[cfg(feature = "workload-client")]
fn project_snapshot_rejects_invalid_d1_and_service_bindings() {
    use foundation_sandbox::project_deploy::workload_build::build_project_worker;
    use foundation_sandbox::shared::limits::SandboxLimits;
    use std::sync::Arc;

    let _pool = foundation_core::valtron::initialize_pool(67, Some(2));
    block_on_future(async move {
        let version = FoundationCloudflareDeployer::VERSION;
        for (case_name, wrangler_toml) in [
            (
                "empty d1 database_id",
                r#"main = "build/worker/shim.mjs"
compatibility_date = "2026-05-12"
[[d1_databases]]
binding = "AUTH_DB"
database_id = "  "
"#,
            ),
            (
                "empty service target",
                r#"main = "build/worker/shim.mjs"
compatibility_date = "2026-05-12"
[[services]]
binding = "AUTH_CORE"
service = ""
"#,
            ),
            (
                "empty service environment",
                r#"main = "build/worker/shim.mjs"
compatibility_date = "2026-05-12"
[[services]]
binding = "AUTH_CORE"
service = "foundation-auth-core"
environment = "   "
"#,
            ),
        ] {
            let root = tempfile::tempdir().unwrap();
            let project = root.path().join("project");
            let staging = root.path().join("staging");
            std::fs::create_dir_all(&project).unwrap();
            std::fs::create_dir_all(&staging).unwrap();
            std::fs::write(
                project.join("Sandboxfile"),
                format!("FROM ewe/Cloudflare:{version}\n"),
            )
            .unwrap();
            std::fs::write(project.join("wrangler.toml"), wrangler_toml).unwrap();

            let ctx = Ctx::host();
            ctx.store(NativeFs::for_host(root.path()).unwrap());
            let target = WorkerPublicationTarget {
                project: "a".repeat(64).parse().unwrap(),
                name: "bad-bindings".parse().unwrap(),
                tool: WorkerBase::Ewe(version.into()),
            };
            let result = build_project_worker(
                &ctx,
                Arc::new(FakeWorkerBuild),
                &project,
                &staging,
                target,
                SandboxLimits::default(),
            )
            .await;
            assert!(
                matches!(result, Err(DeployError::InvalidPlan { .. })),
                "case `{case_name}` should fail with InvalidPlan"
            );
        }
    });
}

#[test]
#[cfg(feature = "workload-client")]
fn project_snapshot_builds_full_inline_ewe_cloudflare_with_vars_and_all_bindings_without_wrangler_toml(
) {
    use foundation_deployment_cloudflare::deploy::{validate, Binding, DoMigration};
    use foundation_sandbox::project_deploy::workload_build::build_project_worker;
    use foundation_sandbox::shared::limits::SandboxLimits;
    use foundation_sandbox::shared::sandboxfile::Sandboxfile;
    use std::sync::Arc;

    let _pool = foundation_core::valtron::initialize_pool(67, Some(2));
    block_on_future(async move {
        let version = FoundationCloudflareDeployer::VERSION;
        let source = format!(
            "FROM ewe/Cloudflare:{version}\n\
NAME auth-full-inline\n\
COMPATIBILITY_DATE 2026-05-12\n\
MAIN build/worker/shim.mjs\n\
ENV TENANT_NAME=\"Acme Corp\"\n\
VAR APP_ENV=production\n\
VAR DISPLAY_TITLE \"Auth Control Plane\"\n\
BIND DO SESSION_DO SessionDo\n\
BIND D1 AUTH_DB 11111111-2222-3333-4444-555555555555\n\
BIND SERVICE AUTH_CORE foundation-auth-core\n\
BIND SEND_EMAIL ALERT_EMAIL alerts@example.com\n\
MIGRATE v1 sqlite SessionDo\n"
        );
        let parsed = Sandboxfile::parse(&source).expect("full inline recipe parses");
        assert_eq!(
            Sandboxfile::parse(&parsed.print()).expect("canonical printed recipe reparses"),
            parsed
        );

        let root = tempfile::tempdir().unwrap();
        let (project, staging) = (root.path().join("project"), root.path().join("staging"));
        std::fs::create_dir_all(&project).unwrap();
        std::fs::create_dir_all(&staging).unwrap();
        std::fs::write(project.join("Sandboxfile"), &source).unwrap();
        assert!(!project.join("wrangler.toml").exists());

        let ctx = Ctx::host();
        ctx.store(NativeFs::for_host(root.path()).unwrap());
        let target = WorkerPublicationTarget {
            project: "a".repeat(64).parse().unwrap(),
            name: "auth-full-inline".parse().unwrap(),
            tool: WorkerBase::Ewe(version.into()),
        };
        let prepared = build_project_worker(
            &ctx,
            Arc::new(FakeWorkerBuild),
            &project,
            &staging,
            target,
            SandboxLimits::default(),
        )
        .await
        .expect("full inline ewe/Cloudflare build succeeds without wrangler.toml");

        let expected_bindings = [
            Binding::DurableObject { name: "SESSION_DO".into(), class_name: "SessionDo".into() },
            Binding::D1 {
                name: "AUTH_DB".into(),
                database_id: "11111111-2222-3333-4444-555555555555".into(),
            },
            Binding::Service { name: "AUTH_CORE".into(), service: "foundation-auth-core".into() },
            Binding::SendEmail {
                name: "ALERT_EMAIL".into(),
                destination_address: Some("alerts@example.com".into()),
                allowed_destination_addresses: Vec::new(),
            },
            Binding::PlainText { name: "APP_ENV".into(), value: "production".into() },
            Binding::PlainText { name: "DISPLAY_TITLE".into(), value: "Auth Control Plane".into() },
            Binding::PlainText { name: "TENANT_NAME".into(), value: "Acme Corp".into() },
        ];
        assert_eq!(prepared.modules.script_name(), Some("auth-full-inline"));
        assert_eq!(
            prepared.manifest.script_name.as_deref(),
            Some("auth-full-inline")
        );
        assert_eq!(prepared.modules.bindings(), expected_bindings.as_slice());
        assert_eq!(
            prepared.modules.migrations(),
            &[DoMigration {
                tag: "v1".into(),
                new_sqlite_classes: vec!["SessionDo".into()],
                renamed_classes: Vec::new(),
            }]
        );
        validate(&DeploymentPlan {
            worker: WorkerDeployment {
                name: "auth-full-inline".into(),
                main: prepared.manifest.main_module.clone().into(),
                compatibility_date: "2026-05-12".into(),
                cpu_ms: None,
            },
            bindings: prepared.modules.bindings().to_vec(),
            migrations: prepared.modules.migrations().to_vec(),
            containers: Vec::new(),
            routes: Vec::new(),
            secrets: Vec::new(),
        })
        .expect("full inline DeploymentPlan passes validation");
    });
}

#[test]
#[cfg(feature = "workload-client")]
fn project_snapshot_forwards_vars_from_config_file() {
    use foundation_deployment_cloudflare::deploy::{validate, Binding};
    use foundation_sandbox::project_deploy::workload_build::build_project_worker;
    use foundation_sandbox::shared::limits::SandboxLimits;
    use std::sync::Arc;

    let _pool = foundation_core::valtron::initialize_pool(67, Some(2));
    block_on_future(async move {
        let version = FoundationCloudflareDeployer::VERSION;
        let root = tempfile::tempdir().unwrap();
        let project = root.path().join("project");
        let staging = root.path().join("staging");
        std::fs::create_dir_all(&project).unwrap();
        std::fs::create_dir_all(&staging).unwrap();
        std::fs::write(
            project.join("Sandboxfile"),
            format!("FROM ewe/Cloudflare:{version}\nCONFIG cloudflare.toml\n"),
        )
        .unwrap();
        std::fs::write(
            project.join("cloudflare.toml"),
            r#"name = "config-vars-worker"
main = "build/worker/shim.mjs"
compatibility_date = "2026-05-12"

[vars]
TENANT_NAME = "Acme Corp"
MAX_RETRIES = 3
ENABLE_STREAMING = true
RATIO = 1.5
"#,
        )
        .unwrap();
        assert!(!project.join("wrangler.toml").exists());

        let ctx = Ctx::host();
        ctx.store(NativeFs::for_host(root.path()).unwrap());
        let target = WorkerPublicationTarget {
            project: "a".repeat(64).parse().unwrap(),
            name: "config-vars".parse().unwrap(),
            tool: WorkerBase::Ewe(version.into()),
        };
        let prepared = build_project_worker(
            &ctx,
            Arc::new(FakeWorkerBuild),
            &project,
            &staging,
            target,
            SandboxLimits::default(),
        )
        .await
        .expect("CONFIG cloudflare.toml [vars] build succeeds");

        let expected = vec![
            Binding::PlainText {
                name: "ENABLE_STREAMING".into(),
                value: "true".into(),
            },
            Binding::PlainText {
                name: "MAX_RETRIES".into(),
                value: "3".into(),
            },
            Binding::PlainText {
                name: "RATIO".into(),
                value: "1.5".into(),
            },
            Binding::PlainText {
                name: "TENANT_NAME".into(),
                value: "Acme Corp".into(),
            },
        ];
        assert_eq!(prepared.modules.script_name(), Some("config-vars-worker"));
        assert_eq!(prepared.modules.bindings(), expected.as_slice());

        let plan = DeploymentPlan {
            worker: WorkerDeployment {
                name: "config-vars".into(),
                main: prepared.manifest.main_module.clone().into(),
                compatibility_date: "2026-05-12".into(),
                cpu_ms: None,
            },
            bindings: prepared.modules.bindings().to_vec(),
            migrations: prepared.modules.migrations().to_vec(),
            containers: Vec::new(),
            routes: Vec::new(),
            secrets: Vec::new(),
        };
        validate(&plan).expect("config-file [vars] DeploymentPlan passes validation");
    });
}
