//! Helpers for the KMS tests.

use foundation_context::Ctx;
use foundation_core::env::Env;

/// A host context with the real effect sources installed.
pub fn test_ctx() -> (Ctx, Env) {
    let ctx = Ctx::host();
    let env = foundation_core::env::install(&ctx, foundation_core::env::system)
        .expect("install the effect sources");
    (ctx, env)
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

/// Check for a credential without returning its value to the caller.
#[cfg(any(feature = "kms-aws", feature = "kms-gcp"))]
pub fn has_live_value(name: &str) -> bool {
    std::env::var_os(name)
        .as_deref()
        .and_then(std::ffi::OsStr::to_str)
        .is_some_and(|value| !value.trim().is_empty())
}

/// Run the test and clean up its deployed resources once, even after a panic.
///
/// A failed deployment retains responsibility for any partial resources.
pub async fn with_test_resource<
    Resource,
    ResultValue,
    Error,
    Deploy,
    Test,
    Cleanup,
    CleanupOutput,
>(
    label: &str,
    deploy: Deploy,
    exercise: impl FnOnce(Resource) -> Test,
    cleanup: impl FnOnce() -> Cleanup,
) -> ResultValue
where
    Error: std::fmt::Debug,
    Deploy: std::future::Future<Output = Result<Resource, Error>>,
    Test: std::future::Future<Output = ResultValue>,
    Cleanup: std::future::Future<Output = Result<CleanupOutput, Error>>,
{
    use futures_util::FutureExt as _;

    let deployed = deploy
        .await
        .unwrap_or_else(|error| panic!("deploy {label}: {error:?}"));
    let outcome = std::panic::AssertUnwindSafe(async { exercise(deployed).await })
        .catch_unwind()
        .await;
    let cleanup = cleanup().await;
    match outcome {
        Ok(value) => {
            cleanup.unwrap_or_else(|error| panic!("clean up {label}: {error:?}"));
            value
        }
        Err(payload) => {
            if let Err(error) = cleanup {
                eprintln!("clean up {label} after a test failure: {error:?}");
            }
            std::panic::resume_unwind(payload);
        }
    }
}
