use std::sync::Arc;

use foundation_context::Ctx;
use foundation_deployment_cloudflare::deploy::wrangler::WranglerOutputLimits;
use foundation_deployment_cloudflare::deploy::FoundationCloudflareDeployer;
use foundation_nativeapis::native::vfs::NativeFs;
use foundation_netio::shared::http::Status;
use foundation_sandbox::host_client::{HostEndpoint, NamedHostError};
use foundation_sandbox::native::workload::{
    cleanup_worker, deploy, DeployFiles, DeployInput, DeployRequest, WorkerBuild,
    WorkerLocalDeployment,
};
use foundation_sandbox::project_deploy::{
    workload_build::build_project_worker, workload_provider::WorkerWorkloadDeployer,
};
use foundation_sandbox::shared::error::SandboxError;
use foundation_sandbox::shared::ids::SandboxId;
use foundation_sandbox::shared::limits::SandboxLimits;
use foundation_sandbox::shared::spec::FirecrackerLaunch;
use foundation_sandbox::shared::worker_workload::WorkerPublicationDestination;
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
        };
        let source = || DeployFiles {
            source: files.clone(),
            staging: files.clone(),
        };
        let host = request.host.as_ref().unwrap();
        let limits = SandboxLimits::default();
        let account = format!("/client/v4/accounts/{ACCOUNT}/workers");
        let destination = server.destination(&current);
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
        assert_eq!(
            selected.service_address.as_deref(),
            Some(destination.address.as_str())
        );
        assert_eq!(registry.routes(&request.name).await.unwrap()[0].id, current);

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
    provider.expect(format!("DELETE {script}"), status, "null");
}
