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

#[cfg(feature = "deploy-cloudflare-cli")]
#[test]
fn cloudflare_help_names_inputs_and_keeps_credentials_out_of_arguments() {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_agent_sandbox"))
        .args(["deploy", "cloudflare", "--help"])
        .output()
        .expect("CLI help runs");
    assert!(output.status.success());
    let help = String::from_utf8(output.stdout).expect("CLI help is text");
    for option in [
        "--name",
        "--email",
        "--account-id",
        "--worker-main",
        "--guest-image",
        "--token-file",
    ] {
        assert!(help.contains(option), "help omits {option}");
    }
    assert!(!help.contains("--api-token"));
}

#[cfg(feature = "deploy-cloudflare-cli")]
#[test]
fn direct_cloudflare_create_rejects_an_incomplete_identity_before_reading_credentials() {
    let command = |identity_args: &[&str]| {
        std::process::Command::new(env!("CARGO_BIN_EXE_agent_sandbox"))
            .args([
                "deploy",
                "cloudflare",
                "--name",
                "dev",
                "--worker-main",
                "missing.js",
                "--guest-image",
                "guest:latest",
                "--token-file",
                "missing-token",
            ])
            .args(identity_args)
            .env("CLOUDFLARE_ACCOUNT_ID", "a".repeat(32))
            .env_remove("CLOUDFLARE_API_TOKEN")
            .output()
            .expect("CLI runs")
    };

    let missing_email = command(&[]);
    assert!(!missing_email.status.success());
    let missing_email = String::from_utf8_lossy(&missing_email.stderr);
    assert!(missing_email.contains("--email"), "{missing_email}");

    let invalid_account = command(&[
        "--email",
        "owner@example.test",
        "--account-id",
        "invalid-account",
    ]);
    assert!(!invalid_account.status.success());
    let invalid_account = String::from_utf8_lossy(&invalid_account.stderr);
    assert!(
        invalid_account.contains("32-digit hexadecimal"),
        "{invalid_account}"
    );
    assert!(!invalid_account.contains("CLOUDFLARE_API_TOKEN"));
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
