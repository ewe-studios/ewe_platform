//! Run the public starter checks with the examples' application fixtures.
mod android;
mod ios;

use super::{device, output::artifact, release, stage, NativeBuildEnv};
use foundation_tasks::{ProcessCommand, TaskContext, TaskError, TaskResult, TaskSet};
use serde::Deserialize;
use std::{
    future::Future,
    path::{Path, PathBuf},
};

async fn version(
    ctx: &TaskContext,
    root: &Path,
    candidate: Option<PathBuf>,
) -> Result<String, TaskError> {
    match candidate {
        Some(path) => Ok(release::published_candidate(ctx, root, &path)
            .await?
            .version),
        None => Ok(stage::config(root)?.version),
    }
}

#[derive(Deserialize)]
struct Fixture {
    server: Server,
    android: android::Fixture,
    ios: ios::Fixture,
    screen: Screen,
}

#[derive(Deserialize)]
struct Screen {
    initial: String,
    after_refresh: String,
    refresh: String,
}

#[derive(Deserialize)]
struct Server {
    package: String,
    binary: String,
    binary_override: String,
    store: String,
    store_file: String,
    readiness_prefix: String,
    seed: String,
    seed_override: String,
    readiness_path: String,
}

async fn fixture(root: &Path) -> Result<Fixture, TaskError> {
    let path =
        root.join("backends/foundation_ui_native/examples/mobile_starter/starter-check.toml");
    let text = blocking::unblock(move || {
        std::fs::read_to_string(&path).map_err(|error| {
            TaskError::operation(format!(
                "Cannot read starter fixture {}: {error}",
                path.display()
            ))
        })
    })
    .await?;
    toml::from_str(&text).map_err(TaskError::operation)
}

impl Server {
    async fn executable(
        &self,
        ctx: &TaskContext,
        root: &Path,
        target: (&str, &str, &str),
    ) -> Result<PathBuf, TaskError> {
        let (kind, name, override_key) = target;
        if let Some(path) = ctx.require::<NativeBuildEnv>()?.devices.get(override_key) {
            return Ok(root.join(path));
        }
        artifact(
            ctx,
            ProcessCommand::new("cargo").current_dir(root).args([
                "build",
                "--locked",
                "--profile",
                "uat",
                "-p",
                &self.package,
                kind,
                name,
                "--message-format=json-render-diagnostics",
            ]),
            name,
            &[],
        )
        .await
    }

    async fn run<F, Fut>(&self, ctx: &TaskContext, root: &Path, work: F) -> TaskResult
    where
        F: FnOnce(String, PathBuf) -> Fut,
        Fut: Future<Output = TaskResult>,
    {
        let host = self
            .executable(ctx, root, ("--bin", &self.binary, &self.binary_override))
            .await?;
        let seed = self
            .executable(ctx, root, ("--example", &self.seed, &self.seed_override))
            .await?;
        let store = tempfile::tempdir().map_err(TaskError::operation)?;
        let command = ProcessCommand::new(host)
            .current_dir(root)
            .arg("127.0.0.1:0")
            .env(self.store.as_str(), store.path().join(&self.store_file));
        device::loopback_server(ctx, command, &self.readiness_prefix, |url| work(url, seed)).await
    }

    async fn seed(ctx: &TaskContext, root: &Path, binary: &Path, url: &str) -> TaskResult {
        ctx.exec(
            ProcessCommand::new(binary)
                .current_dir(root)
                .args(["task", "run", "seed", url]),
        )
        .await
    }
}

pub(super) fn register(
    set: &mut TaskSet,
    ios_name: &'static str,
    android_name: &'static str,
) -> TaskResult {
    set.add(ios_name, "Test the Apple starter application", ios::run)?;
    set.add(
        android_name,
        "Test the Android starter application",
        android::run,
    )
}
