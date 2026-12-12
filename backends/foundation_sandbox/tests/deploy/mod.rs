//! Checks of the typed deployment operation and its command adapter.

use std::path::PathBuf;

use foundation_context::Ctx;
use foundation_core::valtron::block_on_future;
use foundation_deployment_cloudflare::deploy::{CloudflareDeployHost, ContainerImage};
use foundation_sandbox::native::deploy::{
    cloudflare, CloudflareDeployment, CloudflareDeploymentError,
};
use foundation_sandbox::shared::{limits::SandboxLimits, Secret};

#[test]
fn invalid_worker_name_fails_before_the_deployer_needs_an_api() {
    let _pool = foundation_core::valtron::initialize_pool(69, Some(2));

    let ctx = Ctx::host();
    let error = block_on_future(async move {
        cloudflare(
            &ctx,
            CloudflareDeployHost::new(),
            foundation_netio::HttpClientBuilder::new().build(),
            CloudflareDeployment {
                name: "../other-worker".to_string(),
                worker_main: PathBuf::from("index.js"),
                image: ContainerImage::LocalImage("guest:latest".to_string()),
                sandbox_token: Secret::new("test-secret-value"),
                program_runtime: None,
            },
            SandboxLimits::default(),
        )
        .await
    })
    .expect_err("request must fail before its effects");
    assert!(matches!(error, CloudflareDeploymentError::Input(_)));
    assert!(!format!("{error:?}").contains("test-secret-value"));
}

#[cfg(feature = "deploy-cloudflare-cli")]
#[test]
fn cloudflare_help_names_inputs_and_keeps_credentials_out_of_arguments() {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_agent_sandbox"))
        .args(["deploy", "cloudflare", "--help"])
        .output()
        .expect("CLI help runs");
    assert!(output.status.success());
    let help = String::from_utf8(output.stdout).expect("CLI help is text");
    for option in ["--name", "--worker-main", "--guest-image", "--token-file"] {
        assert!(help.contains(option), "help omits {option}");
    }
    assert!(!help.contains("--api-token"));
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

#[cfg(feature = "deployment-project-task")]
mod workload_authority;

#[cfg(feature = "deployment-project-task")]
mod workload_build;

#[cfg(feature = "deployment-project-task")]
mod preset_task;

#[cfg(feature = "deployment-project-task")]
mod preset_engine;
