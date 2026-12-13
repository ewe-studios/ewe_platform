#![cfg(not(feature = "hello-desktop-only"))]
#![cfg(all(
    any(target_os = "macos", target_os = "linux", target_os = "windows"),
    feature = "tasks"
))]
//! Observe the shared frame through Android's accessibility tree.

use std::{
    env, fs,
    path::{Path, PathBuf},
};

use foundation_context::Ctx;
use foundation_core::env as host_env;
use foundation_tasks::{ProcessCommand, TaskContext, TaskEnv, TaskError};
use foundation_ui_native::tasks::device::android as android_device;
use foundation_ui_native::tasks::{
    device::Options,
    fixture::{copy_prepared, prepare_target, FixtureTarget, PreparedTarget},
    NativeBuildEnv,
};

use foundation_ui_native::infrastructure::testing::{
    IndexRepresentation, RemoteApplication, ServerStub,
};

use crate::app::application::IndexView;
use crate::hosts::{PreparationError, PrepareHello};
use crate::protocol::{HelloObservation, HelloProtocol, RemoteObservation};
use crate::shared;

const PACKAGE: &str = "ewe.fixture.framehost";
const ACTIVITY: &str = "ewe.fixture.framehost.MainActivity";
const LOCAL_GREETING: &str = "local-hello";
const SHARED_GREETING: &str = "shared-hello";

pub(crate) struct AndroidDriver {
    fixture: android_device::StagedFixture,
    ctx: TaskContext,
    adb: ProcessCommand,
    options: Options,
    apk: Option<PathBuf>,
}

impl AndroidDriver {
    pub(crate) fn new() -> Self {
        let workspace = PathBuf::from(env!("EWE_HELLO_WORKSPACE"));
        let runs = workspace.join(".artefacts/hello/android");
        let fixture = android_device::StagedFixture::stage(
            "frame-host-",
            &runs,
            &[
                (
                    "settings.gradle.kts",
                    include_bytes!("../../app/android/settings.gradle.kts").as_slice(),
                ),
                (
                    "build.gradle.kts",
                    include_bytes!("../../app/android/build.gradle.kts").as_slice(),
                ),
                (
                    "gradle.properties",
                    include_bytes!("../../app/android/gradle.properties").as_slice(),
                ),
                (
                    "src/main/AndroidManifest.xml",
                    include_bytes!("../../app/android/AndroidManifest.xml").as_slice(),
                ),
                (
                    "src/main/kotlin/MainActivity.kt",
                    include_bytes!("../../app/android/MainActivity.kt").as_slice(),
                ),
            ],
        )
        .expect("create the Android fixture in the worktree");
        fs::create_dir_all(fixture.path().join("src/main/assets"))
            .expect("create the Android asset directory");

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
            apk: None,
        }
    }
}

impl AndroidDriver {
    fn package(&self) -> String {
        format!("{PACKAGE}{}", self.fixture.suffix())
    }

    async fn build_apk(&self) -> Result<PathBuf, TaskError> {
        let library = Path::new(env!("CARGO_MANIFEST_DIR"));
        let workspace = Path::new(env!("EWE_HELLO_WORKSPACE"));
        let manifest = library.join("tests/acceptance/hello/app/android/Cargo.toml");
        let generator = library.join("Cargo.toml");
        let output_root = workspace.join(".artefacts/hello");
        let output = prepare_target(
            &self.ctx,
            PreparedTarget {
                target: FixtureTarget::Android,
                manifest: &manifest,
                generator_manifest: &generator,
                output_root: &output_root,
                ios_profile: "uat",
                ios_deployment: "17.0",
                offline: env::var_os("CARGO_NET_OFFLINE").is_some_and(|value| value == "true"),
            },
        )
        .await?;
        copy_prepared(&output, &self.fixture.path().join("src/main")).await?;
        let manifest = self.fixture.path().join("src/main/assets/theme.json");
        let theme = crate::app::theme::hello_theme().native_manifest();
        blocking::unblock(move || fs::write(manifest, theme))
            .await
            .map_err(TaskError::operation)?;
        android_device::build_apk_with(
            &self.ctx,
            ProcessCommand::new("gradle").arg(format!(
                "-PeweAndroidLibrary={}",
                workspace.join("mobile/android").display()
            )),
            self.fixture.path(),
            self.fixture.suffix(),
            Path::new("build/outputs/apk/debug/FrameHost-debug.apk"),
        )
        .await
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
        let session = android_device::ApplicationSession::open(
            &self.ctx,
            self.adb.clone(),
            &self.options,
            apk.clone(),
            package.clone(),
            None,
        )
        .await
        .expect("install the Android Hello application");
        let session = session
            .launch_launcher(&[])
            .await
            .expect("launch the Android Hello application");
        let result = async {
            let mut observed = session.observe_named(&[SHARED_GREETING], None).await?;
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
                session
                    .screenshot_to(PathBuf::from(output).join("hello-android.png"))
                    .await?;
            }
            observed
                .elements
                .remove(SHARED_GREETING)
                .map(|element| element.text)
                .ok_or_else(|| TaskError::operation("The named greeting is missing"))
        }
        .await;
        let label = session
            .complete(result)
            .await
            .expect("run and clean up the Android Hello application");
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
pub(crate) struct RemoteAndroidDriver {
    prepared: Option<AndroidDriver>,
    session: Option<AndroidSession>,
}

struct AndroidSession {
    session: android_device::ApplicationSession,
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
    type Index = IndexView;

    async fn configure(server: &ServerStub, index: IndexView) -> IndexRepresentation {
        shared::register_index(server, index, false);
        IndexRepresentation::NativeFrame
    }

    async fn open(&mut self, server: &ServerStub) -> RemoteObservation {
        let endpoint = server.endpoint();
        let driver = self.prepared.take().expect("prepare the Android fixture");
        let package = driver.package();
        let session = android_device::ApplicationSession::open(
            &driver.ctx,
            driver.adb.clone(),
            &driver.options,
            driver.prepared_apk().clone(),
            package.clone(),
            Some(endpoint),
        )
        .await
        .expect("install the Android remote client");
        let component = format!("{package}/{ACTIVITY}");
        let session = session
            .launch_component(&component, &[("server", endpoint)])
            .await
            .expect("launch the Android remote client");
        let session = AndroidSession {
            session,
            previous: None,
        };
        let session = self.session.insert(session);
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
            .session
            .close()
            .await
            .expect("remove the Android client and server port forwarding");
    }

    async fn abort(mut self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        if let Some(session) = self.session.take() {
            session.session.close().await?;
        }
        Ok(())
    }
}

impl AndroidSession {
    async fn observe(&self, phase: &str) -> RemoteObservation {
        let changed = self
            .previous
            .as_deref()
            .map(|prior| (SHARED_GREETING, prior));
        let mut observed = self
            .session
            .observe_named(&[LOCAL_GREETING, SHARED_GREETING], changed)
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
            self.session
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
