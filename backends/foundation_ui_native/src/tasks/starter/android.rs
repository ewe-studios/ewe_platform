//! Build and verify the public Android starter.
use super::{fixture, Server};
use crate::tasks::{
    device::android::{self, Screen},
    NativeBuildEnv,
};
use clap::Args;
use foundation_tasks::{ProcessCommand, TaskContext, TaskError, TaskResult};
use serde::Deserialize;
use std::{ffi::OsString, fs, path::PathBuf};

#[derive(Args)]
pub(super) struct Options {
    #[arg(long)]
    maven: Option<PathBuf>,
    /// Use the exact version of a signed and published candidate.
    #[arg(long, conflicts_with = "maven")]
    candidate: Option<PathBuf>,
}

#[derive(Deserialize)]
pub(super) struct Fixture {
    package: String,
    activity: String,
    server_extra: String,
    count_label: String,
}

pub(super) async fn run(ctx: TaskContext, args: Options) -> TaskResult {
    let env = ctx.require::<NativeBuildEnv>()?;
    let root = env.root().await?;
    let sdk = PathBuf::from(
        env.devices
            .get("ANDROID_HOME")
            .ok_or_else(|| TaskError::operation("Set ANDROID_HOME to the Android SDK"))?,
    );
    let fixture = fixture(&root).await?;
    let version = super::version(&ctx, &root, args.candidate).await?;

    let temporary = tempfile::tempdir().map_err(TaskError::operation)?;
    let stage = temporary.path();
    let starter = stage.join("starter");
    fs::create_dir(&starter).map_err(TaskError::operation)?;
    ctx.exec(
        ProcessCommand::new("rsync")
            .current_dir(&root)
            .args([
                "-a",
                "--exclude",
                "build",
                "--exclude",
                ".gradle",
                "--exclude",
                ".kotlin",
                "--exclude",
                "local.properties",
                "backends/foundation_ui_native/examples/mobile_starter/android/",
            ])
            .arg(&starter),
    )
    .await?;
    let mut gradle = ProcessCommand::new(root.join("mobile/android/gradlew"))
        .current_dir(&root)
        .env("ANDROID_SDK_ROOT", &sdk)
        .arg(format!("-PeweVersion={version}"));
    if let Some(repository) = args.maven {
        let mut option = OsString::from("-PeweRepository=");
        option.push(
            root.join(repository)
                .canonicalize()
                .map_err(TaskError::operation)?,
        );
        gradle = gradle.arg(option);
    } else {
        gradle = gradle.env("GRADLE_USER_HOME", stage.join("gradle"));
    }
    ctx.exec(gradle.arg("-p").arg(&starter).arg(":app:assembleDebug"))
        .await?;

    let settings = &env.devices;
    let image = if settings.get("EWE_THEME_CAPTURES").is_some() {
        "google_apis"
    } else {
        "aosp_atd"
    };
    let (ctx, root, fixture) = (&ctx, root.as_path(), &fixture);
    android::with_device(ctx, root, &sdk, stage, image, |adb| async move {
        fixture
            .server
            .run(ctx, root, |url, seed| {
                let adb_for_work = adb.clone();
                android::with_reverse(ctx, adb, url, move |url| async move {
                    let adb = adb_for_work;
                    ctx.exec(
                        adb.clone()
                            .args(["install", "-r"])
                            .arg(starter.join("app/build/outputs/apk/debug/app-debug.apk")),
                    )
                    .await?;
                    let component =
                        format!("{}/{}", fixture.android.package, fixture.android.activity);
                    ctx.exec(adb.clone().args([
                        "shell",
                        "am",
                        "start",
                        "-n",
                        &component,
                        "--es",
                        &fixture.android.server_extra,
                        &url,
                    ]))
                    .await?;
                    let screen = Screen::configured(ctx, adb, &fixture.android.package, settings)?;
                    let check = &fixture.screen;
                    let label = &fixture.android.count_label;
                    screen
                        .wait(&[label, &check.initial, &check.refresh], &[])
                        .await?;
                    Server::seed(ctx, root, &seed, &url).await?;
                    screen.tap(&check.refresh, &[&check.initial]).await?;
                    screen
                        .wait(&[label, &check.after_refresh, &check.refresh], &[])
                        .await?;
                    Ok(())
                })
            })
            .await
    })
    .await
}
