//! Run the two Todo apps on Android.
use super::{
    device::{self, text},
    stage, NativeBuildEnv,
};
use clap::Args;
use foundation_tasks::{ProcessCommand, TaskContext, TaskError, TaskResult};
use foundation_ui_native::tasks::project::resources;
use foundation_ui_project::application::Target;
use std::{
    ffi::OsString,
    path::{Path, PathBuf},
};

#[derive(Args)]
pub(super) struct Options {
    #[arg(long)]
    maven: Option<PathBuf>,
}
pub(super) async fn todo(ctx: TaskContext, args: Options) -> TaskResult {
    run(&ctx, args).await
}

struct Device<'a> {
    ctx: &'a TaskContext,
    root: &'a Path,
    adb: ProcessCommand,
    options: &'a device::Options,
}
impl Device<'_> {
    fn adb(&self) -> ProcessCommand {
        self.adb.clone()
    }
    fn screen<'a>(
        &'a self,
        package: &'a str,
    ) -> Result<super::android_screen::Screen<'a>, TaskError> {
        foundation_ui_native::tasks::device::android::Screen::configured(
            self.ctx,
            self.adb(),
            package,
            self.options,
        )
        .map(super::android_screen::Screen)
    }
    async fn ui(&self, mode: &str) -> TaskResult {
        let package = if mode.starts_with("server") {
            "ewe.todo"
        } else {
            "ewe.todo.local"
        };
        self.screen(package)?
            .todo(mode, self.options.get("EWE_THEME_CAPTURES").map(Path::new))
            .await
    }
    async fn install(&self, apk: PathBuf) -> TaskResult {
        self.ctx
            .exec(self.adb().args(["install", "-r"]).arg(apk))
            .await
    }
    async fn start(&self, url: &str) -> TaskResult {
        let flag = |k| {
            self.options
                .get(k)
                .and_then(|s| s.to_str())
                .unwrap_or("false")
        };
        self.ctx
            .exec(self.adb().args([
                "shell",
                "am",
                "start",
                "-n",
                "ewe.todo/.MainActivity",
                "--es",
                "server",
                url,
                "--ez",
                "rpc",
                flag("EWE_TODO_RPC"),
                "--ez",
                "socket",
                flag("EWE_TODO_SOCKET"),
            ]))
            .await
    }
    async fn instrument(&self, args: &[&str], expected: &str) -> TaskResult {
        let report = text(
            self.ctx,
            self.adb()
                .args(["shell", "am", "instrument", "-w"])
                .args(args.iter().copied())
                .arg("ewe.todo.test/ewe.todo.ReplayCheck"),
        )
        .await?;
        if !report.contains(expected) {
            return Err(TaskError::operation(format!(
                "Missing instrumentation result: {expected}"
            )));
        }
        Ok(())
    }
    async fn connected<F, Fut>(&self, url: String, work: F) -> TaskResult
    where
        F: FnOnce(String) -> Fut,
        Fut: std::future::Future<Output = TaskResult>,
    {
        foundation_ui_native::tasks::device::android::with_reverse(self.ctx, self.adb(), url, work)
            .await
    }
    async fn apps(&self, exe: &Path) -> TaskResult {
        let projects = self.root.join("backends/foundation_ui_native/examples/ui_todo/android");
        self.install(projects.join("todo_on_device/app/build/outputs/apk/debug/app-debug.apk"))
            .await?;
        self.install(projects.join("todo_server/app/build/outputs/apk/debug/app-debug.apk"))
            .await?;
        self.install(
            projects.join(
                "todo_server/app/build/outputs/apk/androidTest/debug/app-debug-androidTest.apk",
            ),
        )
        .await?;
        self.ctx
            .exec(
                self.adb()
                    .args(["shell", "am", "force-stop", "ewe.todo.local"]),
            )
            .await?;
        self.ctx
            .exec(
                self.adb()
                    .args(["shell", "am", "start", "-n", "ewe.todo.local/.MainActivity"]),
            )
            .await?;
        self.ui("offline").await?;
        device::server(self.ctx, self.root, exe, |url| {
            self.connected(url, |url| async move {
                self.ctx
                    .exec(self.adb().args(["shell", "am", "force-stop", "ewe.todo"]))
                    .await?;
                self.start(&url).await?;
                self.ui("server").await?;
                device::data_server(self.ctx, self.root, |data| {
                    self.connected(data, |data| async move {
                        self.instrument(
                            &["-e", "data", "true", "-e", "server", &data],
                            "GetTodo returned the requested UUID, Buy milk, and NotFound.",
                        )
                        .await
                    })
                })
                .await?;
                self.instrument(
                    &["-e", "subscriptions", "true", "-e", "server", &url],
                    "delivered targeted expiry.",
                )
                .await?;
                self.instrument(&["-e", "server", &url], "Repeated delete succeeded.")
                    .await?;
                self.start(&url).await?;
                self.ui("server-delete").await?;
                self.ctx
                    .exec(self.adb().args([
                        "shell",
                        "am",
                        "start",
                        "-n",
                        "ewe.todo.local/.MainActivity",
                    ]))
                    .await?;
                self.ui("isolation").await?;
                if self.options.get("EWE_THEME_CAPTURES").is_some() {
                    self.ui("theme-review").await?;
                }
                Ok(())
            })
        })
        .await
    }
}

async fn run(ctx: &TaskContext, args: Options) -> TaskResult {
    let env = ctx.require::<NativeBuildEnv>()?;
    let root = env.root().await?;
    let sdk = PathBuf::from(
        env.devices
            .get("ANDROID_HOME")
            .ok_or_else(|| TaskError::operation("Set ANDROID_HOME to the Android SDK"))?,
    );
    let temp = tempfile::tempdir().map_err(TaskError::operation)?;
    build_apps(ctx, &root, &sdk, args.maven.as_deref(), temp.path()).await?;
    let exe = device::host(ctx, &root).await?;
    let settings = &env.devices;
    let image = if settings.get("EWE_THEME_CAPTURES").is_some() {
        "google_apis"
    } else {
        "aosp_atd"
    };
    foundation_ui_native::tasks::device::android::with_device(
        ctx,
        &root,
        &sdk,
        temp.path(),
        image,
        |adb| async {
            Device {
                ctx,
                root: &root,
                adb,
                options: settings,
            }
            .apps(&exe)
            .await
        },
    )
    .await
}

async fn build_apps(
    ctx: &TaskContext,
    root: &Path,
    sdk: &Path,
    maven: Option<&Path>,
    stage_dir: &Path,
) -> TaskResult {
    let config = stage::config(root)?;
    let mut gradle = ProcessCommand::new(root.join("mobile/android/gradlew"))
        .current_dir(root)
        .env("ANDROID_SDK_ROOT", sdk)
        .arg(format!("-PeweVersion={}", config.version));
    if let Some(repo) = maven {
        let mut arg = OsString::from("-PeweRepository=");
        arg.push(
            root.join(repo)
                .canonicalize()
                .map_err(TaskError::operation)?,
        );
        gradle = gradle.arg(arg);
    } else {
        gradle = gradle.env("GRADLE_USER_HOME", stage_dir.join("gradle"));
    }
    let projects = root.join("backends/foundation_ui_native/examples/ui_todo/android");
    for app in ["todo_on_device", "todo_server"] {
        let app_dir = projects.join(app);
        let inputs = resources::prepare(
            ctx,
            &root.join("backends/foundation_ui_native/examples/ui_todo"),
            &app_dir.join("app/build/resource-inputs"),
            Target::Android,
            false,
        )
        .await?;
        ctx.exec(
            inputs.apply(
                gradle
                    .clone()
                    .arg("-p")
                    .arg(app_dir)
                    .arg(":app:assembleDebug")
                    .args((app == "todo_server").then_some(":app:assembleDebugAndroidTest")),
            ),
        )
        .await?;
    }
    Ok(())
}
