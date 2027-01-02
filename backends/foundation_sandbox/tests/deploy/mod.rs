//! Checks of the typed deployment operation and its command adapter.

use std::path::PathBuf;

use foundation_context::Ctx;
use foundation_core::valtron::block_on_future;
use foundation_deployment_cloudflare::deploy::{CloudflareDeployHost, ContainerImage};
use foundation_sandbox::native::deploy::{
    cloudflare, CloudflareDeployment, CloudflareDeploymentError,
};
use foundation_sandbox::shared::{limits::SandboxLimits, personal_host::PersonalHostKey, Secret};

#[test]
fn invalid_personal_token_fails_before_the_deployer_needs_an_api() {
    let _pool = foundation_core::valtron::initialize_pool(69, Some(2));

    let ctx = Ctx::host();
    let error = block_on_future(async move {
        cloudflare(
            &ctx,
            CloudflareDeployHost::new(),
            foundation_netio::HttpClientBuilder::new().build(),
            CloudflareDeployment {
                identity: PersonalHostKey::new(&"a".repeat(32), "owner@example.test", "dev")
                    .unwrap(),
                worker_main: PathBuf::from("index.js"),
                image: ContainerImage::LocalImage("guest:latest".to_string()),
                sandbox_token: Secret::new("test-secret-value invalid"),
                program_runtime: None,
            },
            "https://unused.example.test",
            SandboxLimits::default(),
        )
        .await
    })
    .expect_err("request must fail before its effects");
    assert!(matches!(error, CloudflareDeploymentError::Input(_)));
    assert!(!format!("{error:?}").contains("test-secret-value"));
}

#[test]
fn cloudflare_create_keeps_the_transport_open_for_the_boot_deadline() {
    use foundation_sandbox::shared::ids::DriverId;
    let limits = SandboxLimits::default();
    let local = limits.clone().for_remote_create(Some(DriverId::Docker));
    assert_eq!(local.rpc_timeout, limits.rpc_timeout);
    let cloudflare = limits.for_remote_create(Some(DriverId::CloudflareContainer));
    assert_eq!(cloudflare.rpc_timeout, cloudflare.create_deadline());
    assert!(cloudflare.rpc_timeout > local.rpc_timeout);
}

#[cfg(feature = "deploy-cloudflare-cli")]
mod secrets_manifest;

#[cfg(feature = "worker-publication-service")]
mod workload_authority;

#[cfg(feature = "deployment-project-task")]
pub(crate) mod workload_provider;

#[cfg(feature = "deployment-project-task")]
mod workload_build;

#[cfg(feature = "deployment-project-task")]
mod preset_task;

#[cfg(feature = "deployment-project-task")]
mod preset_engine;

#[test]
fn direct_cloudflare_operation_refuses_to_mutate_without_a_verified_receipt() {
    let _pool = foundation_core::valtron::initialize_pool(69, Some(2));
    let ctx = Ctx::host();
    let error = block_on_future(async move {
        cloudflare(
            &ctx,
            CloudflareDeployHost::new(),
            foundation_netio::HttpClientBuilder::new().build(),
            CloudflareDeployment {
                identity: PersonalHostKey::new(&"a".repeat(32), "owner@example.test", "dev")
                    .unwrap(),
                worker_main: PathBuf::from("index.js"),
                image: ContainerImage::LocalImage("guest:latest".into()),
                sandbox_token: Secret::new("fixture-token"),
                program_runtime: None,
            },
            "https://unused.example.test",
            SandboxLimits::default(),
        )
        .await
    })
    .expect_err("the operation cannot send an unjournaled mutation");
    assert!(
        error
            .to_string()
            .contains("verified direct provisioning receipt"),
        "{error}"
    );
}
