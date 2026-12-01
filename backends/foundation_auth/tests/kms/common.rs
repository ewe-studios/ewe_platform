//! Helpers for the KMS tests.

use foundation_context::Ctx;
use foundation_core::env::Env;
use foundation_db::core::state::FileStateStore;
use foundation_deployment::provider_client::ProviderClient;
use foundation_netio::HttpClientBuilder;

/// A host context with the real effect sources installed.
pub fn test_ctx() -> (Ctx, Env) {
    let ctx = Ctx::host();
    let env = foundation_core::env::install(&ctx, foundation_core::env::system)
        .expect("install the effect sources");
    (ctx, env)
}

/// A provider client over a state store in `dir`, for a KMS test-resource
/// deployment.
pub fn deployment_client(dir: &tempfile::TempDir) -> ProviderClient<FileStateStore> {
    let store = FileStateStore::with_root(dir.path().join("state"));
    ProviderClient::with_client(
        HttpClientBuilder::new().build(),
        "foundation-auth-kms-tests",
        "test",
        store,
        Ctx::host(),
    )
}

/// Whether the Docker command-line interface (CLI) answers.
pub fn docker_available() -> bool {
    std::process::Command::new("docker")
        .arg("info")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}
