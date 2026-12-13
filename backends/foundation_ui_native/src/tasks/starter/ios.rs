//! Verify the public Apple starter on an iPhone simulator.
use super::{fixture, Server};
use crate::tasks::{
    device::{self, cleanup, cleanup_command, fetch_nonempty, sim, text},
    output::device_query as query,
    stage, NativeBuildEnv,
};
use clap::Args;
use foundation_tasks::{ProcessCommand, TaskContext, TaskError, TaskResult};
use serde::Deserialize;
use serde_json::Value;
use std::{
    fs,
    path::{Path, PathBuf},
    time::Duration,
};

#[derive(Args)]
pub(super) struct Starter {
    #[arg(long)]
    local_package: Option<PathBuf>,
    /// Use the exact version of a signed and published candidate.
    #[arg(long, conflicts_with = "local_package")]
    candidate: Option<PathBuf>,
}

#[derive(Deserialize)]
pub(super) struct Fixture {
    public_product: String,
    scheme: String,
    default_server: String,
}

async fn driver(ctx: &TaskContext, root: &Path, temp: &Path) -> Result<PathBuf, TaskError> {
    let env = ctx.require::<NativeBuildEnv>()?;
    if let Some(exe) = env.devices.get("EWE_AXE_BIN") {
        return Ok(PathBuf::from(exe));
    }
    let archive = temp.join("axe.tgz");
    ctx.exec(env.apple_command(root,"curl").args(["--fail","--silent","--show-error","--location","https://github.com/cameroncooke/AXe/releases/download/v2.1.1/AXe-macOS-homebrew-v2.1.1.tar.gz","-o"]).arg(&archive)).await?;
    if stage::digest(&archive).await?
        != "e8a4d873fe49e38d70b8fe1bea180658b5b997f5501561755e304641b1395256"
    {
        return Err(TaskError::operation("Invalid simulator driver checksum"));
    }
    let dest = temp.join("driver");
    fs::create_dir(&dest).map_err(TaskError::operation)?;
    ctx.exec(
        env.apple_command(root, "tar")
            .arg("-xzf")
            .arg(archive)
            .arg("-C")
            .arg(&dest),
    )
    .await?;
    let sign = |file: &Path| {
        env.apple_command(root, "codesign")
            .args(["--force", "--sign", "-", "--timestamp=none"])
            .arg(file)
    };
    for entry in dest
        .join("Frameworks")
        .read_dir()
        .map_err(TaskError::operation)?
    {
        let path = entry.map_err(TaskError::operation)?.path();
        if path.extension().is_some_and(|v| v == "framework") {
            ctx.exec(sign(&path)).await?;
        }
    }
    let exe = dest.join("axe");
    ctx.exec(sign(&exe)).await?;
    Ok(exe)
}

async fn new_device(ctx: &TaskContext, root: &Path, stage: &Path) -> Result<String, TaskError> {
    let env = ctx.require::<NativeBuildEnv>()?;
    let json = query(ctx, sim(&env, root).args(["list", "-j", "runtimes"])).await?;
    let info: Value = serde_json::from_slice(&json).map_err(TaskError::operation)?;
    let runtime = info["runtimes"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|r| {
            let id = r["identifier"].as_str()?;
            if r["isAvailable"] != true || !id.contains(".iOS-") {
                return None;
            }
            let device = r["supportedDeviceTypes"]
                .as_array()?
                .iter()
                .find(|d| d["productFamily"] == "iPhone")?["identifier"]
                .as_str()?;
            let version = r["version"]
                .as_str()?
                .split('.')
                .map(str::parse::<u32>)
                .collect::<Result<Vec<_>, _>>()
                .ok()?;
            Some((version, id, device))
        })
        .max_by(|a, b| a.0.cmp(&b.0))
        .ok_or_else(|| TaskError::operation("Install an iOS runtime with iPhone support"))?;
    let name = format!(
        "Ewe package test {}",
        stage.file_name().unwrap_or_default().to_string_lossy()
    );
    text(
        ctx,
        sim(&env, root).args(["create", &name, runtime.2, runtime.1]),
    )
    .await
}

#[derive(Deserialize)]
struct Control {
    #[serde(rename = "type")]
    kind: Option<String>,
    #[serde(rename = "AXLabel")]
    label: Option<String>,
    #[serde(default)]
    children: Vec<Self>,
}
fn has(nodes: &[Control], kind: &str, label: &str) -> bool {
    nodes.iter().any(|c| {
        c.kind.as_deref() == Some(kind) && c.label.as_deref() == Some(label)
            || has(&c.children, kind, label)
    })
}
async fn count(ctx: &TaskContext, axe: &Path, id: &str, n: &str, refresh: &str) -> TaskResult {
    device::wait_for(
        ctx,
        Duration::from_secs(60),
        Duration::from_millis(350),
        "the starter count",
        || async {
            let snapshot = query(
                ctx,
                ProcessCommand::new(axe).args(["describe-ui", "--udid", id]),
            )
            .await?;
            let controls: Vec<Control> =
                serde_json::from_slice(&snapshot).map_err(TaskError::operation)?;
            Ok(has(&controls, "StaticText", n) && has(&controls, "Button", refresh))
        },
    )
    .await
}

pub(super) async fn run(ctx: TaskContext, args: Starter) -> TaskResult {
    let env = ctx.require::<NativeBuildEnv>()?;
    let root = env.root().await?;
    if !cfg!(target_os = "macos") {
        return Err(TaskError::operation(
            "The iOS test requires macOS and Xcode",
        ));
    }
    let fixture = fixture(&root).await?;
    let candidate = args.candidate.is_some();
    let version = super::version(&ctx, &root, args.candidate).await?;
    let repository = stage::config(&root)?.repository;

    let temp = tempfile::tempdir().map_err(TaskError::operation)?;
    let stage = temp.path();
    let consumer = stage.join("consumer");
    fs::create_dir(&consumer).map_err(TaskError::operation)?;
    let example = root.join("backends/foundation_ui_native/examples/mobile_starter/ios");
    ctx.exec(
        env.apple_command(&root, "cp")
            .arg("-R")
            .arg(example.join("Starter.xcodeproj"))
            .arg(example.join("App"))
            .arg(&consumer),
    )
    .await?;
    let axe = driver(&ctx, &root, stage).await?;

    let (ctx, root, env, axe, consumer) = (
        &ctx,
        root.as_path(),
        env.as_ref(),
        axe.as_path(),
        consumer.as_path(),
    );
    let fixture = &fixture;
    fixture
        .server
        .run(ctx, root, |url, seed| async move {
            fetch_nonempty(
                ctx,
                &format!("{url}{}", fixture.server.readiness_path),
                &stage.join("initial.bin"),
            )
            .await?;
            let project = consumer.join("Starter.xcodeproj");
            let file = project.join("project.pbxproj");
            let project_text = fs::read_to_string(&file).map_err(TaskError::operation)?;
            let section = project_text
                .split_once("/* Begin XCSwiftPackageProductDependency")
                .ok_or_else(|| TaskError::operation("Missing public package product"))?
                .1;
            let pattern =
                regex::Regex::new(r"productName = (\w+);").map_err(TaskError::operation)?;
            if pattern
                .captures_iter(section)
                .map(|v| v[1].to_owned())
                .collect::<Vec<_>>()
                != [fixture.ios.public_product.as_str()]
            {
                return Err(TaskError::operation(
                    "The starter must use only the public EweUI product",
                ));
            }
            let package = args
                .local_package
                .map(|p| root.join(p).canonicalize())
                .transpose()
                .map_err(TaskError::operation)?;
            if candidate {
                crate::tasks::swift::point_candidate_project(&file, &repository, &version, None)?;
            } else {
                crate::tasks::swift::point_project(
                    &file,
                    &repository,
                    &version,
                    package.as_deref(),
                )?;
            }
            let app = consumer.join("App/App.swift");
            let source = fs::read_to_string(&app).map_err(TaskError::operation)?;
            if source.matches(&fixture.ios.default_server).count() != 1 {
                return Err(TaskError::operation(
                    "Cannot identify the example server address",
                ));
            }
            fs::write(app, source.replace(&fixture.ios.default_server, &url))
                .map_err(TaskError::operation)?;
            let supplied = env.devices.get("EWE_IOS_DEVICE");
            let id = if let Some(id) = supplied {
                id.to_string_lossy().into_owned()
            } else {
                new_device(ctx, root, stage).await?
            };
            let run = async {
                ctx.exec(sim(env, root).args(["bootstatus", &id, "-b"]))
                    .await?;
                let products = stage.join("products");
                let arch = if std::env::consts::ARCH == "aarch64" {
                    "arm64"
                } else {
                    std::env::consts::ARCH
                };
                let command = env
                    .apple_command(root, "xcodebuild")
                    .arg("-project")
                    .arg(&project)
                    .args([
                        "-scheme",
                        &fixture.ios.scheme,
                        "-destination",
                        "generic/platform=iOS Simulator",
                        "-derivedDataPath",
                    ])
                    .arg(&products)
                    .args([
                        &format!("ARCHS={arch}"),
                        "ONLY_ACTIVE_ARCH=YES",
                        "CODE_SIGNING_ALLOWED=NO",
                        "build",
                    ]);
                ctx.exec(crate::tasks::swift::configure_xcode(ctx, command, &project).await?)
                    .await?;
                let app = products.join("Build/Products/Debug-iphonesimulator/Starter.app");
                let bundle = text(
                    ctx,
                    env.apple_command(root, "/usr/libexec/PlistBuddy")
                        .args(["-c", "Print :CFBundleIdentifier"])
                        .arg(app.join("Info.plist")),
                )
                .await?;
                crate::tasks::project::launch(
                    ctx,
                    foundation_ui_project::application::Target::Ios,
                    &id,
                    &bundle,
                    "",
                    &app,
                )
                .await?;
                let screen = &fixture.screen;
                count(ctx, axe, &id, &screen.initial, &screen.refresh).await?;
                Server::seed(ctx, root, &seed, &url).await?;
                ctx.exec(env.apple_command(root, axe).args([
                    "tap",
                    "--label",
                    &screen.refresh,
                    "--udid",
                    &id,
                ]))
                .await?;
                count(ctx, axe, &id, &screen.after_refresh, &screen.refresh).await
            }
            .await;
            if supplied.is_some() {
                return run;
            }
            let shutdown = cleanup_command(ctx, sim(env, root).args(["shutdown", &id])).await;
            let delete = cleanup_command(ctx, sim(env, root).args(["delete", &id])).await;
            cleanup(run, cleanup(shutdown, delete))
        })
        .await
}
