use std::sync::atomic::Ordering;
use std::sync::Arc;

use foundation_context::Ctx;
use foundation_deployment_cloudflare::deploy::wrangler::WranglerOutputLimits;
use foundation_deployment_cloudflare::deploy::FoundationCloudflareDeployer;
use foundation_nativeapis::native::vfs::NativeFs;
use foundation_netio::shared::http::Status;
use foundation_sandbox::host_client::{HostEndpoint, NamedHostError, SandboxRoute};
use foundation_sandbox::native::task_history::{TaskRun, TaskStore};
use foundation_sandbox::native::workload::{
    cleanup_worker, deploy, recover_worker_task, DeployFiles, DeployInput, DeployRequest,
    WorkerBuild, WorkerDeployOptions, WorkerLocalDeployment,
};
use foundation_sandbox::project_deploy::{
    workload_build::build_project_worker, workload_provider::WorkerWorkloadDeployer,
};
use foundation_sandbox::shared::error::SandboxError;
use foundation_sandbox::shared::ids::SandboxId;
use foundation_sandbox::shared::limits::SandboxLimits;
use foundation_sandbox::shared::spec::FirecrackerLaunch;
use foundation_sandbox::shared::task_history::{
    TaskCaller, TaskDescriptor, TaskId, TaskOperation, TaskReason, TaskRecovery, TaskScope,
    TaskState, TaskTarget,
};
use foundation_sandbox::shared::worker_workload::WorkerPublicationDestination;
use foundation_sandbox::shared::workload_capabilities::{
    WorkerWorkloadFormat, WorkloadCapabilities,
};
use foundation_sandbox::shared::Secret;
use foundation_tasks::Cancellation;

use crate::deploy::workload_provider::{BuildFixture, Provider, ACCOUNT, TOKEN};
use crate::workload_client::transport::worker_client;

use super::{plane, registration};

#[test]
#[expect(
    clippy::too_many_lines,
    reason = "the fixture checks successive deployments"
)]
fn named_worker_deploys_without_a_guest_and_preserves_selection_after_failure() {
    crate::pool::block_on(async {
        let ctx = Ctx::host();
        ctx.store(foundation_core::env::system(&ctx).unwrap());
        let root = tempfile::tempdir_in(env!("CARGO_MANIFEST_DIR")).unwrap();
        let files = build_fixture(&ctx, root.path());
        let provider = Arc::new(Provider::default());
        ctx.store(WorkerLocalDeployment::new(
            WorkerWorkloadDeployer::new(provider.clone(), WranglerOutputLimits::default()),
            |host| {
                assert_eq!(host.account(), ACCOUNT);
                assert!(matches!(
                    host.owner(),
                    "owner@example.net" | "other@example.net"
                ));
                Ok(Secret::new(TOKEN))
            },
        ));
        let (owner, identity, url) = plane("owner@example.net");
        let record = registration(HostEndpoint::CloudflareToken { host: owner, url }, identity);
        let current: SandboxId = "000000000001".parse().unwrap();
        let failed: SandboxId = "000000000002".parse().unwrap();
        let canceled: SandboxId = "000000000003".parse().unwrap();
        let (client, registry, server) = worker_client(
            &ctx,
            record.clone(),
            vec![current.clone(), failed.clone(), canceled.clone()],
        );
        let request = DeployRequest {
            host: Some(record.registration.name),
            name: "web".parse().unwrap(),
            input: DeployInput::ProjectOrArchive("project".into()),
            firecracker_launch: FirecrackerLaunch::HostDefault,
            worker_options: WorkerDeployOptions::default(),
        };
        let source = || DeployFiles {
            source: files.clone(),
            staging: files.clone(),
        };
        let host = request.host.as_ref().unwrap();
        let limits = SandboxLimits::default();
        let account = format!("/client/v4/accounts/{ACCOUNT}/workers");
        let destination = server.destination(&current);
        *server.advertised.lock().unwrap() = [None, None].into();
        provider.expect_publication(&account, &script_path(&account, &destination), "first");
        let selected = deploy(
            &ctx,
            &client,
            source(),
            request.clone(),
            limits.clone(),
            Arc::new(|_| {}),
        )
        .await
        .unwrap();
        assert_eq!(selected.id, current);
        assert_eq!(server.preflights.load(Ordering::Relaxed), 1);
        assert_eq!(
            selected.service_address.as_deref(),
            Some(destination.address.as_str())
        );
        assert_eq!(registry.routes(&request.name).await.unwrap()[0].id, current);

        for fresh in [
            None,
            Some(WorkloadCapabilities {
                workers: vec![WorkerWorkloadFormat::JavaScript],
                ..Default::default()
            }),
        ] {
            *server.advertised.lock().unwrap() = [
                Some(WorkloadCapabilities {
                    workers: vec![WorkerWorkloadFormat::Rust],
                    ..Default::default()
                }),
                fresh,
            ]
            .into();
            assert!(matches!(
                deploy(
                    &ctx,
                    &client,
                    source(),
                    request.clone(),
                    limits.clone(),
                    Arc::new(|_| {})
                )
                .await,
                Err(NamedHostError::Sandbox(
                    SandboxError::UnsupportedCapability { .. }
                ))
            ));
            assert_eq!(server.selected_id(), Some(current.clone()));
            assert_eq!(registry.routes(&request.name).await.unwrap()[0].id, current);
            provider.assert_idle();
        }

        *server.identities.lock().unwrap() = [
            record.identity.clone(),
            foundation_sandbox::host_client::HostIdentity::new([1; 32]),
        ]
        .into();
        assert!(matches!(
            deploy(
                &ctx,
                &client,
                source(),
                request.clone(),
                limits.clone(),
                Arc::new(|_| {})
            )
            .await,
            Err(NamedHostError::HostIdentityChanged { .. })
        ));
        assert_eq!(server.selected_id(), Some(current.clone()));
        assert_eq!(registry.routes(&request.name).await.unwrap()[0].id, current);
        provider.assert_idle();

        *server.contradictory.lock().unwrap() = Some(current.clone());
        assert!(matches!(
            cleanup_worker(&ctx, &client, host, &request.name, None).await,
            Err(NamedHostError::Sandbox(SandboxError::Unauthorized))
        ));
        provider.assert_idle();

        let candidate = script_path(&account, &server.destination(&failed));
        provider.expect_publication(&account, &candidate, "foreign");
        let error = deploy(
            &ctx,
            &client,
            source(),
            request.clone(),
            limits.clone(),
            Arc::new(|_| {}),
        )
        .await
        .unwrap_err();
        assert!(error.to_string().contains(failed.as_str()));
        assert_eq!(
            cleanup_worker(&ctx, &client, host, &request.name, None)
                .await
                .unwrap()
                .as_slice(),
            std::slice::from_ref(&failed)
        );
        provider.assert_idle();
        assert!(matches!(
            cleanup_worker(&ctx, &client, host, &request.name, Some(current.clone())).await,
            Err(NamedHostError::Sandbox(SandboxError::Unauthorized))
        ));
        expect_cleanup(&provider, &account, &candidate, Status::OK);
        assert_eq!(
            cleanup_worker(&ctx, &client, host, &request.name, Some(failed.clone()))
                .await
                .unwrap(),
            Vec::<SandboxId>::new()
        );
        assert_eq!(*server.removed.lock().unwrap(), [failed]);
        assert_eq!(server.selected_id(), Some(current.clone()));
        assert_eq!(registry.routes(&request.name).await.unwrap()[0].id, current);

        let cancel_ctx = ctx.fork();
        let cancel = Cancellation::new();
        cancel_ctx.store(cancel.clone());
        let candidate = script_path(&account, &server.destination(&canceled));
        provider.expect_publication(&account, &candidate, "first");
        provider.on_next_deployment_read(move || cancel.cancel());
        expect_cleanup(&provider, &account, &candidate, Status::OK);
        let result = deploy(
            &cancel_ctx,
            &client,
            source(),
            request.clone(),
            limits.clone(),
            Arc::new(|_| {}),
        )
        .await;
        assert!(
            matches!(result, Err(NamedHostError::Sandbox(SandboxError::Rpc { code, .. })) if code == "canceled")
        );
        assert_eq!(server.removed.lock().unwrap().last(), Some(&canceled));
        assert_eq!(server.selected_id(), Some(current.clone()));

        let (owner, identity, url) = plane("other@example.net");
        let other = registration(HostEndpoint::CloudflareToken { host: owner, url }, identity);
        let (other_client, other_registry, other_server) =
            worker_client(&ctx, other, vec![current.clone()]);
        let other_destination = other_server.destination(&current);
        assert_ne!(destination, other_destination);
        provider.expect_publication(
            &account,
            &script_path(&account, &other_destination),
            "first",
        );
        let result = deploy(
            &ctx,
            &other_client,
            source(),
            request.clone(),
            limits,
            Arc::new(|_| {}),
        )
        .await
        .unwrap();
        assert_eq!(
            result.service_address.as_deref(),
            Some(other_destination.address.as_str())
        );
        assert_eq!(
            other_registry.routes(&request.name).await.unwrap()[0].id,
            current
        );
        assert_eq!(server.selected_id(), Some(current));
        provider.assert_idle();
    });
}

#[test]
#[expect(
    clippy::too_many_lines,
    reason = "exercise provider recovery and cleanup over successive runs"
)]
fn task_history_recovers_a_lost_upload_and_retries_retired_cleanup() {
    crate::pool::block_on(async {
        const JS: &[u8] = b"export default {};";
        let ctx = Ctx::host();
        ctx.store(foundation_core::env::system(&ctx).unwrap());
        let root = tempfile::tempdir_in(env!("CARGO_MANIFEST_DIR")).unwrap();
        let files = build_fixture(&ctx, root.path());
        let provider = Arc::new(Provider::default());
        ctx.store(WorkerLocalDeployment::new(
            WorkerWorkloadDeployer::new(provider.clone(), WranglerOutputLimits::default()),
            |_| Ok(Secret::new(TOKEN)),
        ));
        let (owner, identity, url) = plane("owner@example.net");
        let endpoint = HostEndpoint::CloudflareToken {
            host: owner.clone(),
            url,
        };
        let record = registration(endpoint.clone(), identity.clone());
        let limits = SandboxLimits::default();
        let current: SandboxId = "000000000001".parse().unwrap();
        let candidate: SandboxId = "000000000002".parse().unwrap();
        let canceled: SandboxId = "000000000003".parse().unwrap();
        let (client, registry, server) = worker_client(
            &ctx,
            record.clone(),
            vec![current.clone(), candidate.clone(), canceled.clone()],
        );
        let host = record.registration.name;
        let name: foundation_sandbox::shared::ids::SlaveName = "web".parse().unwrap();
        let deploy_request = DeployRequest {
            host: Some(host.clone()),
            name: name.clone(),
            input: DeployInput::ProjectOrArchive("project".into()),
            firecracker_launch: FirecrackerLaunch::HostDefault,
            worker_options: WorkerDeployOptions::default(),
        };
        let source = || DeployFiles {
            source: files.clone(),
            staging: files.clone(),
        };
        let account = format!("/client/v4/accounts/{ACCOUNT}/workers");
        let previous_script = script_path(&account, &server.destination(&current));
        let candidate_script = script_path(&account, &server.destination(&candidate));
        let canceled_script = script_path(&account, &server.destination(&canceled));
        provider.expect_publication(&account, &previous_script, "first");
        deploy(
            &ctx,
            &client,
            source(),
            deploy_request.clone(),
            limits.clone(),
            Arc::new(|_| {}),
        )
        .await
        .unwrap();
        let store = Arc::new(TaskStore::new(&ctx, (*files).clone(), &limits));
        let descriptor = || TaskDescriptor {
            id: TaskId::generate(&ctx),
            parent: None,
            operation: TaskOperation::Replace,
            scope: TaskScope {
                plane: identity.clone(),
                personal: Some(owner.clone()),
                caller: TaskCaller::TokenOwner,
            },
            target: TaskTarget {
                host: host.clone(),
                workload: Some(name.clone()),
            },
            created_ms: 0,
        };

        let interrupted = descriptor();
        let original = ctx.fork();
        original.store(
            TaskRun::start(&ctx, store.clone(), interrupted.clone(), None)
                .await
                .unwrap(),
        );
        expect_lost_upload(&provider, &account, &candidate_script);
        assert!(deploy(
            &original,
            &client,
            source(),
            deploy_request.clone(),
            limits.clone(),
            Arc::new(|_| {})
        )
        .await
        .is_err());
        assert_eq!(server.selected_id(), Some(current.clone()));
        drop(original);
        let recovered = TaskRun::recover(store.clone(), interrupted, None)
            .await
            .unwrap();
        let recover = |action| {
            recover_worker_task(
                &ctx,
                &recovered,
                &client,
                &host,
                Some(&endpoint),
                action,
                &limits,
            )
        };

        expect_account(&provider, &account);
        provider.expect_deployment(&candidate_script, "first");
        provider.expect_modules(&candidate_script, b"export default [];");
        assert!(recover(TaskRecovery::Resume).await.is_err());
        let saved = recovered.current().await.unwrap();
        assert_eq!(saved.state, TaskState::Blocked);
        assert_eq!(
            saved.client_events.last().unwrap().reason,
            Some(TaskReason::Conflict)
        );
        assert_eq!(server.selected_id(), Some(current.clone()));

        expect_account(&provider, &account);
        provider.expect(
            format!("GET {candidate_script}/deployments"),
            Status::NotFound,
            "null",
        );
        assert!(recover(TaskRecovery::Resume).await.is_err());
        assert_eq!(
            recovered
                .current()
                .await
                .unwrap()
                .client_events
                .last()
                .unwrap()
                .reason,
            Some(TaskReason::ProviderOutcomeUnknown)
        );

        expect_readback(&provider, &account, &candidate_script, JS);
        expect_account(&provider, &account);
        expect_account(&provider, &account);
        provider.expect_deployment(&candidate_script, "first");
        expect_account(&provider, &account);
        provider.expect(
            format!("GET {candidate_script}/subdomain"),
            Status::OK,
            r#"{"enabled":false,"previews_enabled":false}"#,
        );
        provider.expect(
            format!("POST {candidate_script}/subdomain"),
            Status::OK,
            r#"{"enabled":true,"previews_enabled":false}"#,
        );
        provider.expect_deployment(&candidate_script, "first");
        expect_cleanup(
            &provider,
            &account,
            &previous_script,
            Status::ServiceUnavailable,
        );
        assert!(recover(TaskRecovery::Resume).await.is_err());
        assert_eq!(server.selected_id(), Some(candidate.clone()));
        let saved = recovered.current().await.unwrap();
        assert_eq!(saved.state, TaskState::Waiting);
        assert_eq!(
            saved.client_events.last().unwrap().reason,
            Some(TaskReason::CleanupPending)
        );

        let claim = recovered
            .recovery_intent(&ctx, TaskRecovery::Retry)
            .await
            .unwrap();
        expect_cleanup(&provider, &account, &previous_script, Status::OK);
        recover(TaskRecovery::Retry).await.unwrap();
        recovered.release_intent(&claim).await.unwrap();
        assert_eq!(*server.removed.lock().unwrap(), [current]);
        let saved = recovered.current().await.unwrap();
        assert_eq!(saved.state, TaskState::Completed);
        assert_eq!(saved.attempt, 2);
        assert_eq!(registry.routes(&name).await.unwrap()[0].id, candidate);

        let canceled_task = descriptor();
        let original = ctx.fork();
        original.store(
            TaskRun::start(&ctx, store.clone(), canceled_task.clone(), None)
                .await
                .unwrap(),
        );
        expect_lost_upload(&provider, &account, &canceled_script);
        assert!(deploy(
            &original,
            &client,
            source(),
            deploy_request,
            limits.clone(),
            Arc::new(|_| {})
        )
        .await
        .is_err());
        drop(original);
        let run = TaskRun::recover(store, canceled_task, None).await.unwrap();
        expect_readback(&provider, &account, &canceled_script, JS);
        expect_cleanup(&provider, &account, &canceled_script, Status::OK);
        recover_worker_task(
            &ctx,
            &run,
            &client,
            &host,
            Some(&endpoint),
            TaskRecovery::Cancel,
            &limits,
        )
        .await
        .unwrap();
        assert_eq!(run.current().await.unwrap().state, TaskState::Canceled);
        assert_eq!(server.removed.lock().unwrap().last(), Some(&canceled));
        assert_eq!(server.selected_id(), Some(candidate));
        provider.assert_idle();
    });
}

#[test]
fn a_probe_without_capabilities_still_needs_exact_preflight() {
    crate::pool::block_on(async {
        let ctx = Ctx::host();
        ctx.store(foundation_core::env::system(&ctx).unwrap());
        let root = tempfile::tempdir_in(env!("CARGO_MANIFEST_DIR")).unwrap();
        let files = build_fixture(&ctx, root.path());
        ctx.store(WorkerBuild::new(|_, _, _| {
            panic!("a denied preflight must prevent the build")
        }));
        let (owner, identity, url) = plane("owner@example.net");
        let record = registration(HostEndpoint::CloudflareToken { host: owner, url }, identity);
        let (client, registry, server) = worker_client(&ctx, record.clone(), Vec::new());
        *server.advertised.lock().unwrap() = [None].into();
        server.reject_preflight.store(true, Ordering::Relaxed);
        let request = DeployRequest {
            host: Some(record.registration.name),
            name: "web".parse().unwrap(),
            input: DeployInput::ProjectOrArchive("project".into()),
            firecracker_launch: FirecrackerLaunch::HostDefault,
            worker_options: WorkerDeployOptions::default(),
        };
        let error = deploy(
            &ctx,
            &client,
            DeployFiles {
                source: files.clone(),
                staging: files,
            },
            request.clone(),
            SandboxLimits::default(),
            Arc::new(|_| {}),
        )
        .await
        .unwrap_err();
        assert!(matches!(
            error,
            NamedHostError::Sandbox(SandboxError::UnsupportedCapability { .. })
        ));
        assert_eq!(server.preflights.load(Ordering::Relaxed), 1);
        assert_eq!(
            registry.routes(&request.name).await.unwrap(),
            Vec::<SandboxRoute>::new()
        );
    });
}

#[test]
fn a_worker_only_probe_refuses_a_named_linux_program() {
    crate::pool::block_on(async {
        let ctx = Ctx::host();
        ctx.store(foundation_core::env::system(&ctx).unwrap());
        let root = tempfile::tempdir_in(env!("CARGO_MANIFEST_DIR")).unwrap();
        let files = build_fixture(&ctx, root.path());
        std::fs::write(
            root.path().join("project/Sandboxfile"),
            "FROM oci:registry.example.test/python:3.12
CMD [\"python3\",\"app.py\"]
",
        )
        .unwrap();
        let (owner, identity, url) = plane("owner@example.net");
        let record = registration(HostEndpoint::CloudflareToken { host: owner, url }, identity);
        let (client, registry, server) = worker_client(&ctx, record.clone(), Vec::new());
        let request = DeployRequest {
            host: Some(record.registration.name),
            name: "web".parse().unwrap(),
            input: DeployInput::ProjectOrArchive("project".into()),
            firecracker_launch: FirecrackerLaunch::HostDefault,
            worker_options: WorkerDeployOptions::default(),
        };
        let error = deploy(
            &ctx,
            &client,
            DeployFiles {
                source: files.clone(),
                staging: files,
            },
            request.clone(),
            SandboxLimits::default(),
            Arc::new(|_| {}),
        )
        .await
        .unwrap_err();
        assert!(matches!(
            error, NamedHostError::Sandbox(SandboxError::UnsupportedCapability { capability })
                if capability == "named Linux programs for x86_64"
        ));
        assert_eq!(server.preflights.load(Ordering::Relaxed), 0);
        assert_eq!(
            registry.routes(&request.name).await.unwrap(),
            Vec::<SandboxRoute>::new()
        );
    });
}

fn expect_account(provider: &Provider, account: &str) {
    provider.expect(
        format!("GET {account}/subdomain"),
        Status::OK,
        r#"{"subdomain":"example"}"#,
    );
}

fn expect_lost_upload(provider: &Provider, account: &str, script: &str) {
    expect_account(provider, account);
    provider.expect(format!("GET {account}/scripts"), Status::OK, "[]");
    provider.expect(format!("PUT {script}"), Status::ServiceUnavailable, "null");
}

fn expect_readback(provider: &Provider, account: &str, script: &str, javascript: &[u8]) {
    expect_account(provider, account);
    provider.expect_deployment(script, "first");
    provider.expect_modules(script, javascript);
    provider.expect_deployment(script, "first");
}

fn build_fixture(ctx: &Ctx, root: &std::path::Path) -> Arc<NativeFs> {
    let project = root.join("project");
    std::fs::create_dir(&project).unwrap();
    let version = FoundationCloudflareDeployer::VERSION;
    std::fs::write(
        project.join("Sandboxfile"),
        format!("FROM ewe/Cloudflare:{version}\n"),
    )
    .unwrap();
    std::fs::write(
        project.join("wrangler.toml"),
        "main = \"build/index.js\"\ncompatibility_date = \"2026-05-12\"\n",
    )
    .unwrap();
    ctx.store(NativeFs::for_host(root).unwrap());
    let stage_root = root.to_path_buf();
    ctx.store(WorkerBuild::new(move |ctx, path, target| {
        let stage_root = stage_root.clone();
        Box::pin(async move {
            build_project_worker(
                &ctx,
                Arc::new(BuildFixture),
                &stage_root.join(path),
                &stage_root,
                target,
                SandboxLimits::default(),
            )
            .await
            .map_err(|error| NamedHostError::TransportFailure {
                reason: error.to_string(),
            })
        })
    }));
    Arc::new(NativeFs::new(root).unwrap())
}

fn script_path(account: &str, candidate: &WorkerPublicationDestination) -> String {
    format!("{account}/scripts/{}", candidate.script)
}

fn expect_cleanup(provider: &Provider, account: &str, script: &str, status: Status) {
    provider.expect(
        format!("GET {account}/subdomain"),
        Status::OK,
        r#"{"subdomain":"example"}"#,
    );
    provider.expect(
        format!("GET /client/v4/accounts/{ACCOUNT}/access/apps"),
        Status::OK,
        "[]",
    );
    provider.expect(format!("DELETE {script}"), status, "null");
}

#[test]
fn deploy_worker_rejects_provider_token_secret_before_preflight() {
    crate::pool::block_on(async {
        let ctx = Ctx::host();
        ctx.store(foundation_core::env::system(&ctx).unwrap());
        let root = tempfile::tempdir_in(env!("CARGO_MANIFEST_DIR")).unwrap();
        let files = build_fixture(&ctx, root.path());
        let (owner, identity, url) = plane("owner@example.net");
        let record = registration(HostEndpoint::CloudflareToken { host: owner, url }, identity);
        let (client, _, server) = worker_client(&ctx, record.clone(), Vec::new());
        let request = DeployRequest {
            host: Some(record.registration.name),
            name: "web".parse().unwrap(),
            input: DeployInput::ProjectOrArchive("project".into()),
            firecracker_launch: FirecrackerLaunch::HostDefault,
            worker_options: WorkerDeployOptions {
                secrets: vec!["CLOUDFLARE_API_TOKEN".into()],
                with_cf_access: false,
                allow_emails: Vec::new(),
            },
        };
        let error = deploy(
            &ctx,
            &client,
            DeployFiles {
                source: files.clone(),
                staging: files,
            },
            request,
            SandboxLimits::default(),
            Arc::new(|_| {}),
        )
        .await
        .unwrap_err();
        assert!(matches!(
            error,
            NamedHostError::Sandbox(SandboxError::InvalidSpec { field, .. }) if field == "secrets"
        ));
        assert_eq!(server.preflights.load(Ordering::Relaxed), 0);
    });
}
