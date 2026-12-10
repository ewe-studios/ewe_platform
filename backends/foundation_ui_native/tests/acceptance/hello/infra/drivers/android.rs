//! Observe the shared frame through Android's accessibility tree.

use std::{
    env, fs,
    path::{Path, PathBuf},
};

use foundation_context::Ctx;
use foundation_core::env as host_env;
use foundation_tasks::{ProcessCommand, TaskContext, TaskEnv};
use foundation_ui_native::tasks::{
    android::{build_at, Library},
    device::{android::Screen, Options},
    output::artifact,
    NativeBuildEnv,
};

use super::{shared, HelloObservation, HelloProtocol, RemoteHelloProtocol, RemoteObservation};

const PACKAGE: &str = "ewe.fixture.framehost";
const ACTIVITY: &str = "ewe.fixture.framehost.MainActivity";
const CORE: &str = "hello_android_app";
const LOCAL_GREETING: &str = "local-hello";
const SHARED_GREETING: &str = "shared-hello";

async fn capture(
    screen: &Screen<'_>,
    output: PathBuf,
    filename: impl AsRef<Path>,
) -> Result<(), foundation_tasks::TaskError> {
    let image = screen.screenshot().await?;
    let file = output.join(filename);
    blocking::unblock(move || {
        fs::create_dir_all(output)?;
        fs::write(file, image)
    })
    .await
    .map_err(foundation_tasks::TaskError::operation)
}

pub(super) struct AndroidDriver {
    fixture: tempfile::TempDir,
    workspace: PathBuf,
    ctx: TaskContext,
    adb: ProcessCommand,
    options: Options,
    suffix: String,
}

impl AndroidDriver {
    pub(super) fn new() -> Self {
        let workspace = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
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
        root_ctx.store(
            NativeBuildEnv::new(workspace.clone()).with_host_directories(
                env::var_os("HOME").expect("find the Android toolchain home"),
                runs,
            ),
        );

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
            workspace,
            ctx: TaskContext::new(root_ctx),
            adb,
            options,
            suffix,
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

    async fn package_core(&self) {
        let root = self.fixture.path().join("src/main");
        let libraries = root.join("jniLibs");
        let arguments: &[&str] =
            if env::var_os("CARGO_NET_OFFLINE").is_some_and(|value| value == "true") {
                &["--offline"]
            } else {
                &[]
            };
        build_at(
            &self.ctx,
            &self.workspace,
            &[Library {
                package: CORE,
                library: CORE,
                arguments,
                destinations: vec![libraries.clone()],
            }],
        )
        .await
        .expect("build and stage the ordinary Android Hello core");
        let bindgen = artifact(
            &self.ctx,
            ProcessCommand::new("cargo")
                .current_dir(&self.workspace)
                .args([
                    "build",
                    "--locked",
                    "--release",
                    "-p",
                    "foundation_ui_native",
                    "--features",
                    "bindgen",
                    "--bin",
                    "uniffi-bindgen",
                    "--message-format=json-render-diagnostics",
                ]),
            "uniffi-bindgen",
            &[],
        )
        .await
        .expect("build the workspace binding generator");
        self.ctx
            .exec(
                ProcessCommand::new(bindgen)
                    .current_dir(&self.workspace)
                    .args(["generate", "--library"])
                    .arg(libraries.join("arm64-v8a").join(format!("lib{CORE}.so")))
                    .args(["--crate", CORE, "--language", "kotlin", "--out-dir"])
                    .arg(root.join("kotlin"))
                    .args(["--no-format", "--metadata-no-deps"]),
            )
            .await
            .expect("generate the Android Hello application bindings");
    }

    async fn build_and_install(&self) -> PathBuf {
        self.package_core().await;
        let root = self.fixture.path();
        let manifest = root.join("src/main/assets/theme.json");
        let theme = shared::hello_theme().native_manifest();
        blocking::unblock(move || fs::write(manifest, theme))
            .await
            .expect("write the shared theme resource");
        let apk = root.join("build/outputs/apk/debug/FrameHost-debug.apk");

        self.ctx
            .exec(
                ProcessCommand::new("gradle")
                    .current_dir(root)
                    .arg("--console=plain")
                    .arg(format!("-PeweFixtureSuffix={}", self.suffix))
                    .arg("assembleDebug"),
            )
            .await
            .expect("build the Android fixture");

        self.ctx
            .exec(self.adb.clone().arg("install").arg(&apk))
            .await
            .expect("install the test-owned application");
        apk
    }

    async fn launch(
        &self,
        package: &str,
        endpoint: Option<&str>,
    ) -> Result<(), foundation_tasks::TaskError> {
        let component = format!("{package}/{ACTIVITY}");
        let command = self
            .adb
            .clone()
            .args(["shell", "am", "start", "-W", "-n", &component]);
        let command = if let Some(endpoint) = endpoint {
            command.args(["--es", "server", endpoint])
        } else {
            let launcher = self
                .screen(package)
                .shell(&[
                    "cmd",
                    "package",
                    "resolve-activity",
                    "--brief",
                    "-a",
                    "android.intent.action.MAIN",
                    "-c",
                    "android.intent.category.LAUNCHER",
                    "-p",
                    package,
                ])
                .await?;
            if launcher.lines().last() != Some(component.as_str()) {
                return Err(foundation_tasks::TaskError::operation(
                    "The Android launcher could not resolve the Hello activity.",
                ));
            }
            command.args([
                "-a",
                "android.intent.action.MAIN",
                "-c",
                "android.intent.category.LAUNCHER",
            ])
        };
        self.ctx.exec(command).await?;
        Ok(())
    }
}

impl HelloProtocol for AndroidDriver {
    async fn open_and_observe(&mut self, _frames: &[u8]) -> HelloObservation {
        let apk = self.build_and_install().await;
        let package = self.package();
        let report = self.report();
        let screen = self.screen(&package);
        let observation = async {
            self.launch(&package, None).await?;
            let mut observed = screen
                .observe_named(&report, &[SHARED_GREETING], None)
                .await?;
            let visible_text = screen
                .visible_text("/sdcard/ewe-hello-visible-text.xml")
                .await?;
            assert!(
                visible_text
                    .iter()
                    .all(|text| !text.contains("ChannelFailed")),
                "the embedded Hello launcher has no remote channel error: {visible_text:?}"
            );
            if let Some(output) = env::var_os("EWE_HELLO_CAPTURES") {
                capture(&screen, output.into(), "hello-android.png").await?;
            }
            Ok::<_, foundation_tasks::TaskError>(
                observed
                    .elements
                    .remove(SHARED_GREETING)
                    .expect("observe the greeting")
                    .text,
            )
        }
        .await;
        self.ctx
            .exec(self.adb.clone().args(["uninstall", &package]))
            .await
            .expect("remove the test-owned Android application");
        let label = observation.expect("observe the Android screen");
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
    session: Option<AndroidSession>,
}

struct AndroidSession {
    driver: AndroidDriver,
    package: String,
    report: String,
    forwarded: String,
    previous: Option<String>,
}

impl RemoteHelloProtocol for RemoteAndroidDriver {
    async fn open(&mut self, endpoint: &str) -> RemoteObservation {
        let driver = blocking::unblock(AndroidDriver::new).await;
        driver.build_and_install().await;
        let package = driver.package();
        let report = driver.report();
        let port = endpoint.rsplit(':').next().expect("read the server port");
        let forwarded = format!("tcp:{port}");
        driver
            .ctx
            .exec(driver.adb.clone().args(["reverse", &forwarded, &forwarded]))
            .await
            .expect("forward the isolated server endpoint to Android");
        driver
            .launch(&package, Some(endpoint))
            .await
            .expect("open the Android remote client");
        let session = self.session.insert(AndroidSession {
            driver,
            package,
            report,
            forwarded,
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
            .driver
            .ctx
            .exec(
                session
                    .driver
                    .adb
                    .clone()
                    .args(["reverse", "--remove", &session.forwarded]),
            )
            .await
            .expect("remove the Android server port forwarding");
        session
            .driver
            .ctx
            .exec(
                session
                    .driver
                    .adb
                    .clone()
                    .args(["uninstall", &session.package]),
            )
            .await
            .expect("remove the Android remote client");
    }
}

impl AndroidSession {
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
            capture(
                &screen,
                output.into(),
                format!("server-android-{phase}.png"),
            )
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
