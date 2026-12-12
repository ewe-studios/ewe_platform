//! Prepare only the platform requested by a greeting case.

use foundation_tasks::{TaskContext, TaskError};
use foundation_ui_native::tasks::fixture::{prepare_target, FixtureTarget, PreparedTarget};
use std::path::{Path, PathBuf};

pub(in crate::infra) async fn prepare(
    ctx: &TaskContext,
    target: FixtureTarget,
) -> Result<PathBuf, TaskError> {
    let library = Path::new(env!("CARGO_MANIFEST_DIR"));
    let manifest = library.join("tests/acceptance/greeting/app/android/Cargo.toml");
    let generator = library.join("Cargo.toml");
    let output_root = Path::new(env!("EWE_GREETING_WORKSPACE")).join(".artefacts/greeting");
    prepare_target(
        ctx,
        PreparedTarget {
            target,
            manifest: &manifest,
            generator_manifest: &generator,
            output_root: &output_root,
            ios_profile: "uat",
            ios_deployment: "17.0",
            offline: std::env::var_os("CARGO_NET_OFFLINE").is_some_and(|value| value == "true"),
        },
    )
    .await
}
