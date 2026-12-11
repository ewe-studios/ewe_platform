//! Observe the shared frame through Android's accessibility tree.

use std::{env, fs, path::PathBuf};

use foundation_context::Ctx;
use foundation_core::env as host_env;
use foundation_tasks::{ProcessCommand, TaskContext, TaskEnv, TaskError, TaskResult};
use foundation_ui_native::tasks::device::android as android_device;
use foundation_ui_native::tasks::{
    device::{android::Screen, Options},
    fixture::{copy_prepared, FixtureTarget},
    NativeBuildEnv,
};

use foundation_ui_native::test_infrastructure::ServerStub;

use super::{
    prepared_mobile,
    server_driver::{IndexRepresentation, RemoteApplication},
    shared::{self, application::IndexView},
    HelloObservation, HelloProtocol, PreparationError, PrepareHello, RemoteObservation,
};

const PACKAGE: &str = "ewe.fixture.framehost";
const ACTIVITY: &str = "ewe.fixture.framehost.MainActivity";
const LOCAL_GREETING: &str = "local-hello";
const SHARED_GREETING: &str = "shared-hello";

pub(super) struct AndroidDriver {
    fixture: tempfile::TempDir,
    ctx: TaskContext,
    adb: ProcessCommand,
    options: Options,
    suffix: String,
    apk: Option<PathBuf>,
}

impl AndroidDriver {
    pub(super) fn new() -> Self {
        let workspace = PathBuf::from(env!("EWE_HELLO_WORKSPACE"));
        let runs = workspace.join(".artefacts/hello/android");
        fs::create_dir_all(&runs).expect("create the Android fixture output directory");
        let fixture = tempfile::Builder::new()
            .prefix("frame-host-")
            .tempdir_in(&runs)
            .expect("create the Android fixture in the worktree");
        let root = fixture.path();
        let sources = root.join("src/main");
        let kotlin = sources.join("kotlin");
        fs::create_dir_all(&kotlin).expect("create the Android source directory");
        fs::create_dir_all(sources.join("assets")).expect("create the Android asset directory");
        for (path, bytes) in [
            (
                root.join("settings.gradle.kts"),
                include_bytes!("../../app/android/settings.gradle.kts").as_slice(),
            ),
            (
                root.join("build.gradle.kts"),
                include_bytes!("../../app/android/build.gradle.kts").as_slice(),
            ),
            (
                root.join("gradle.properties"),
                include_bytes!("../../app/android/gradle.properties").as_slice(),
            ),
            (
                sources.join("AndroidManifest.xml"),
                include_bytes!("../../app/android/AndroidManifest.xml").as_slice(),
            ),
            (
                kotlin.join("MainActivity.kt"),
                include_bytes!("../../app/android/MainActivity.kt").as_slice(),
            ),
        ] {
            fs::write(path, bytes).expect("write the Android fixture input");
        }

        let id = root
            .file_name()
            .and_then(std::ffi::OsStr::to_str)
            .and_then(|name| name.strip_prefix("frame-host-"))
            .expect("read the temporary fixture identifier");
        let suffix = format!(".test{}", id.to_ascii_lowercase());

        let root_ctx = Ctx::host();
        host_env::install(&root_ctx, host_env::system).expect("install native effects");
        root_ctx.store(TaskEnv::native(&root_ctx));
        root_ctx.store(NativeBuildEnv::from_workspace().with_host_directories(
            env::var_os("HOME").expect("find the Android toolchain home"),
            runs,
        ));

        let adb = env::var_os("ANDROID_HOME")
            .or_else(|| env::var_os("ANDROID_SDK_ROOT"))
            .map_or_else(
                || PathBuf::from("adb"),
                |root| PathBuf::from(root).join("platform-tools/adb"),
            );
        let adb = match env::var_os("EWE_ANDROID_SERIAL") {
            Some(serial) => ProcessCommand::new(adb).arg("-s").arg(serial),
            None => ProcessCommand::new(adb).arg("-e"),
        };
        let mut options = Options::default();
        options.extend_from_host(&["EWE_ANDROID_VIEW_TIMEOUT", "EWE_ANDROID_VIEW_POLL_MS"]);
        Self {
            fixture,
            ctx: TaskContext::new(root_ctx),
            adb,
            options,
            suffix,
            apk: None,
        }
    }
}

impl AndroidDriver {
    fn package(&self) -> String {
        format!("{PACKAGE}{}", self.suffix)
    }

    fn report(&self) -> String {
        format!("/data/local/tmp/{}.xml", self.package())
    }

    fn screen<'a>(&'a self, package: &'a str) -> Screen<'a> {
        Screen::configured(&self.ctx, self.adb.clone(), package, &self.options)
            .expect("configure the Android screen observer")
    }

    async fn build_apk(&self) -> Result<PathBuf, TaskError> {
        let output = prepared_mobile::prepare(&self.ctx, FixtureTarget::Android).await?;
        copy_prepared(&output, &self.fixture.path().join("src/main")).await?;
        let root = self.fixture.path();
        let manifest = root.join("src/main/assets/theme.json");
        let theme = shared::application::hello_theme().native_manifest();
        blocking::unblock(move || fs::write(manifest, theme))
            .await
            .map_err(TaskError::operation)?;
        let apk = root.join("build/outputs/apk/debug/FrameHost-debug.apk");

        self.ctx
            .exec(
                ProcessCommand::new("gradle")
                    .current_dir(root)
                    .arg("--console=plain")
                    .arg(format!("-PeweFixtureSuffix={}", self.suffix))
                    .arg("assembleDebug"),
            )
            .await?;
        Ok(apk)
    }

    fn prepared_apk(&self) -> &PathBuf {
        self.apk.as_ref().expect("prepare the Android package")
    }
}

impl PrepareHello for AndroidDriver {
    async fn prepare(&mut self) -> Result<(), PreparationError> {
        self.apk = Some(self.build_apk().await?);
        Ok(())
    }
}

impl HelloProtocol for AndroidDriver {
    async fn open_and_observe(&mut self) -> HelloObservation {
        let apk = self.prepared_apk().clone();
        let package = self.package();
        let report = self.report();
        let screen = self.screen(&package);
        let mut label = None;
        foundation_ui_native::tasks::device::android::with_installed_package(
            &self.ctx,
            self.adb.clone(),
            apk.clone(),
            &package,
            || async {
                screen.launch_launcher(&[]).await?;
                let mut observed = screen
                    .observe_named(&report, &[SHARED_GREETING], None)
                    .await?;
                if observed
                    .visible_text
                    .iter()
                    .any(|text| text.contains("ChannelFailed"))
                {
                    return Err(TaskError::operation(format!(
                        "The embedded Hello launcher displays a channel error: {:?}",
                        observed.visible_text
                    )));
                }
                if let Some(output) = env::var_os("EWE_HELLO_CAPTURES") {
                    screen
                        .screenshot_to(PathBuf::from(output).join("hello-android.png"))
                        .await?;
                }
                label = Some(
                    observed
                        .elements
                        .remove(SHARED_GREETING)
                        .ok_or_else(|| TaskError::operation("The named greeting is missing"))?
                        .text,
                );
                Ok(())
            },
        )
        .await
        .expect("run and clean up the Android Hello application");
        let label = label.expect("observe the Android greeting");
        if let Some(output) = env::var_os("EWE_HELLO_DEMO_APPS") {
            let package = package.clone();
            blocking::unblock(move || {
                let output = PathBuf::from(output);
                fs::create_dir_all(&output)?;
                fs::copy(apk, output.join("FrameHost-android.apk"))?;
                fs::write(output.join("FrameHost-android-package.txt"), package)
            })
            .await
            .expect("preserve the Android app for the live demonstration");
        }
        HelloObservation {
            text: label,
            native_window: false,
        }
    }
}

#[derive(Default)]
pub(super) struct RemoteAndroidDriver {
    prepared: Option<AndroidDriver>,
    session: Option<AndroidSession>,
}

struct AndroidSession {
    driver: AndroidDriver,
    package: String,
    report: String,
    installed: android_device::InstalledPackage,
    reverse: android_device::ReverseForward,
    previous: Option<String>,
}

impl PrepareHello for RemoteAndroidDriver {
    async fn prepare(&mut self) -> Result<(), PreparationError> {
        let mut driver = blocking::unblock(AndroidDriver::new).await;
        driver.prepare().await?;
        self.prepared = Some(driver);
        Ok(())
    }
}

impl RemoteApplication for RemoteAndroidDriver {
    async fn configure(server: &ServerStub, index: IndexView) -> IndexRepresentation {
        shared::register_index(server, index, false);
        IndexRepresentation::NativeFrame
    }

    async fn open(&mut self, server: &ServerStub) -> RemoteObservation {
        let endpoint = server.endpoint();
        let driver = self.prepared.take().expect("prepare the Android fixture");
        let package = driver.package();
        let report = driver.report();
        let installed = android_device::InstalledPackage::open(
            &driver.ctx,
            driver.adb.clone(),
            driver.prepared_apk(),
            package.clone(),
        )
        .await
        .expect("install the Android remote client");
        let reverse =
            match android_device::ReverseForward::open(&driver.ctx, driver.adb.clone(), endpoint)
                .await
            {
                Ok(reverse) => reverse,
                Err(error) => {
                    let result = foundation_ui_native::tasks::device::cleanup(
                        Err(error),
                        installed.close().await,
                    );
                    result.expect("forward the Android remote client connection");
                    unreachable!("the Android forwarding error was reported")
                }
            };
        if let Err(error) = driver
            .screen(&package)
            .launch_component(&format!("{package}/{ACTIVITY}"), &[("server", endpoint)])
            .await
        {
            let result =
                foundation_ui_native::tasks::device::cleanup(Err(error), reverse.close().await);
            let result =
                foundation_ui_native::tasks::device::cleanup(result, installed.close().await);
            result.expect("launch the Android remote client");
            unreachable!("the Android launch error was reported")
        }
        let session = self.session.insert(AndroidSession {
            driver,
            package,
            report,
            installed,
            reverse,
            previous: None,
        });
        let observation = session.observe("initial").await;
        session.previous = Some(observation.server_text.clone());
        observation
    }

    async fn observe_update(&mut self) -> RemoteObservation {
        let session = self
            .session
            .as_mut()
            .expect("open Android before observing the update");
        let observation = session.observe("updated").await;
        session.previous = Some(observation.server_text.clone());
        observation
    }

    async fn finish(&mut self) {
        let session = self.session.take().expect("open Android before finishing");
        session
            .close()
            .await
            .expect("remove the Android client and server port forwarding");
    }

    async fn abort(mut self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        if let Some(session) = self.session.take() {
            session.close().await?;
        }
        Ok(())
    }
}

impl AndroidSession {
    async fn close(self) -> TaskResult {
        let cleanup = self.reverse.close().await;
        foundation_ui_native::tasks::device::cleanup(cleanup, self.installed.close().await)
    }

    fn screen(&self) -> Screen<'_> {
        self.driver.screen(&self.package)
    }

    async fn observe(&self, phase: &str) -> RemoteObservation {
        let screen = self.screen();
        let changed = self
            .previous
            .as_deref()
            .map(|prior| (SHARED_GREETING, prior));
        let mut observed = screen
            .observe_named(&self.report, &[LOCAL_GREETING, SHARED_GREETING], changed)
            .await
            .expect("observe both named greetings in one Android window");
        let local = observed
            .elements
            .remove(LOCAL_GREETING)
            .expect("read the upper greeting");
        let server = observed
            .elements
            .remove(SHARED_GREETING)
            .expect("read the lower greeting");
        if let Some(output) = env::var_os("EWE_HELLO_SERVER_CAPTURES") {
            screen
                .screenshot_to(PathBuf::from(output).join(format!("server-android-{phase}.png")))
                .await
                .expect("save the Android server screenshot");
        }
        RemoteObservation {
            local_text: local.text,
            server_text: server.text,
            local_top: f64::from(local.bounds[1]),
            server_top: f64::from(server.bounds[1]),
            session: observed.window,
        }
    }
}
