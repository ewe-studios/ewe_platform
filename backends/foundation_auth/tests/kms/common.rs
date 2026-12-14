//! Helpers for the KMS tests.

use foundation_context::Ctx;
use foundation_core::env::Env;
use futures_util::FutureExt as _;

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

/// Create an isolated directory for a live provider's owner-only files.
pub fn live_state_directory(
    prefix: &str,
    parent: &std::path::Path,
) -> std::io::Result<tempfile::TempDir> {
    let mut builder = tempfile::Builder::new();
    builder.prefix(prefix);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;

        builder.permissions(std::fs::Permissions::from_mode(0o700));
    }
    let directory = builder.tempdir_in(parent)?;
    let probe = directory.path().join(".owner-only");
    drop(foundation_nativeapis::native::vfs::create_new_owned_file(
        &probe,
    )?);
    std::fs::remove_file(probe)?;
    Ok(directory)
}

/// Keep private provider state unless the live test confirms no owned resources remain.
///
/// Before the first poll, the directory is still empty. Once the proof can run,
/// dropping its future must leave any state that the provider wrote.
pub async fn with_live_test_state<T, E: std::fmt::Display>(
    directory: tempfile::TempDir,
    state_exists: impl std::future::Future<Output = Result<bool, E>>,
    proof: impl std::future::Future<Output = T>,
) -> T {
    let mut live_state = RetainLiveState(Some(directory));
    let outcome = std::panic::AssertUnwindSafe(proof).catch_unwind().await;
    match outcome {
        Ok(value) => {
            live_state.clear();
            value
        }
        Err(payload) => {
            match state_exists.await {
                Ok(false) => live_state.clear(),
                Ok(true) => {}
                Err(error) => eprintln!("Check the local cleanup state: {error}"),
            }
            std::panic::resume_unwind(payload);
        }
    }
}

struct RetainLiveState(Option<tempfile::TempDir>);

impl RetainLiveState {
    fn clear(&mut self) {
        if let Some(directory) = self.0.take() {
            if let Err(error) = directory.close() {
                eprintln!("Remove the completed test state directory: {error}");
            }
        }
    }
}

impl Drop for RetainLiveState {
    fn drop(&mut self) {
        if let Some(directory) = self.0.take() {
            let path = directory.keep();
            eprintln!("The private key cleanup state is at {}.", path.display());
        }
    }
}
