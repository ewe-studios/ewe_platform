//! Prepare only the platform requested by a greeting case.

use foundation_tasks::{TaskContext, TaskError};
use foundation_ui_native::tasks::fixture::{FixtureBuild, FixtureTarget};
use futures_util::lock::Mutex;
use std::path::{Path, PathBuf};

static IOS: Mutex<Option<PathBuf>> = Mutex::new(None);
static ANDROID: Mutex<Option<PathBuf>> = Mutex::new(None);

pub(super) async fn prepare(
    ctx: &TaskContext,
    target: FixtureTarget,
) -> Result<PathBuf, TaskError> {
    let cache = match target {
        FixtureTarget::Ios => &IOS,
        FixtureTarget::Android => &ANDROID,
    };
    let mut cached = cache.lock().await;
    if let Some(output) = &*cached {
        return Ok(output.clone());
    }
    let library = Path::new(env!("CARGO_MANIFEST_DIR"));
    let fixture = library.join("tests/acceptance/greeting/app/android/Cargo.toml");
    let generator = library.join("Cargo.toml");
    let output = Path::new(env!("EWE_GREETING_WORKSPACE"))
        .join(".artefacts/greeting")
        .join(match target {
            FixtureTarget::Ios => "ios-application",
            FixtureTarget::Android => "android-application",
        });
    let artifacts = FixtureBuild {
        output,
        targets: vec![target],
        ios_manifest: Some(fixture.clone()),
        android_manifest: Some(fixture),
        binding_dependencies: vec![generator.clone()],
        ios_profile: "uat".into(),
        ios_deployment: "17.0".into(),
        ios_target: None,
        generator_manifest: Some(generator),
        generator: None,
        offline: std::env::var_os("CARGO_NET_OFFLINE").is_some_and(|value| value == "true"),
    };
    let paths = artifacts.run(ctx).await?;
    let output = match target {
        FixtureTarget::Ios => paths.ios,
        FixtureTarget::Android => paths.android,
    }
    .ok_or_else(|| {
        TaskError::operation(format!("No prepared output for the {target:?} fixture"))
    })?;
    *cached = Some(output.clone());
    Ok(output)
}
