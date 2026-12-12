//! Drive the greeting form on the Android emulator.

use std::{
    env, fs,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

use foundation_context::Ctx;
use foundation_core::env as host_env;
use foundation_tasks::{ProcessCommand, TaskContext, TaskEnv, TaskError, TaskResult};
use foundation_ui_native::tasks::{
    device::{android, android::Screen, Options},
    fixture::{copy_prepared, FixtureTarget},
    NativeBuildEnv,
};

use super::prepared_mobile;
use crate::{
    protocol::{BorderState, FormObservation, GreetingProtocol},
    shared, PreparationError, PrepareGreeting,
};

const PACKAGE: &str = "ewe.fixture.greetinghost.greeting";
const ACTIVITY: &str = "ewe.fixture.greetinghost.MainActivity";
const FIELD: &str = "name-input";
const BUTTON: &str = "submit-button";
const GREETING: &str = "greeting-text";
const RED: [u8; 3] = [0xba, 0x1a, 0x1a];
const NEUTRAL: [u8; 3] = [0x77, 0x69, 0x85];

pub(crate) struct AndroidGreetingDriver {
    ctx: TaskContext,
    adb: ProcessCommand,
    options: Options,
    session: Option<AndroidSession>,
}

impl Default for AndroidGreetingDriver {
    fn default() -> Self {
        let root_ctx = Ctx::host();
        host_env::install(&root_ctx, host_env::system).expect("install native effects");
        root_ctx.store(TaskEnv::native(&root_ctx));
        root_ctx.store(NativeBuildEnv::from_workspace());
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
            ctx: TaskContext::new(root_ctx),
            adb,
            options,
            session: None,
        }
    }
}

impl PrepareGreeting for AndroidGreetingDriver {
    async fn prepare(&mut self) -> Result<(), PreparationError> {
        self.ensure_built().await?;
        Ok(())
    }

    async fn finish(&mut self) {
        if let Some(session) = self.session.take() {
            session
                .close()
                .await
                .expect("close the Android greeting client");
        }
    }
}

impl GreetingProtocol for AndroidGreetingDriver {
    async fn open_and_observe(&mut self) -> FormObservation {
        assert!(
            self.session.is_none(),
            "start one greeting emulator per case"
        );
        let apk = self.ensure_built().await.expect("prepare the greeting APK");
        let ctx = Ctx::host();
        foundation_core::env::install(&ctx, foundation_core::env::system)
            .expect("install the fixture effects");
        ctx.store(foundation_ui_runtime::view::ViewIds::range(1, u32::MAX));
        let server = blocking::unblock(move || {
            foundation_ui_native::test_infrastructure::ServerStub::start(ctx, None)
        })
        .await
        .expect("start the fixture server");
        shared::register_index(&server, "bundle.tools.js");
        let (_, actions) = shared::application::action_registry();
        server
            .register_actions(actions)
            .expect("register the greeting actions");
        let endpoint = server.endpoint().to_owned();
        let report = format!("/data/local/tmp/{PACKAGE}.xml");
        let screen = Screen::configured(&self.ctx, self.adb.clone(), PACKAGE, &self.options)
            .expect("configure the Android screen observer");
        let installed = android::InstalledPackage::open(&self.ctx, self.adb.clone(), apk, PACKAGE)
            .await
            .expect("install the greeting Android client");
        let reverse =
            match android::ReverseForward::open(&self.ctx, self.adb.clone(), &endpoint).await {
                Ok(reverse) => reverse,
                Err(error) => {
                    let result = foundation_ui_native::tasks::device::cleanup(
                        Err(error),
                        installed.close().await,
                    );
                    result.expect("forward the greeting client connection");
                    unreachable!("the Android forwarding error was reported");
                }
            };
        if let Err(error) = screen
            .launch_component(
                &format!("{PACKAGE}/{ACTIVITY}"),
                &[("server", endpoint.as_str()), ("actions", "greeting_form")],
            )
            .await
        {
            let result =
                foundation_ui_native::tasks::device::cleanup(Err(error), reverse.close().await);
            let result =
                foundation_ui_native::tasks::device::cleanup(result, installed.close().await);
            result.expect("launch the Android greeting client");
            unreachable!("the Android launch error was reported");
        }
        drop(screen);
        self.session = Some(AndroidSession {
            _server: server,
            ctx: self.ctx.clone(),
            adb: self.adb.clone(),
            options: self.options.clone(),
            report,
            installed,
            reverse,
        });
        self.observation("open").await
    }

    async fn submit_empty_and_observe(&mut self) -> FormObservation {
        self.tap(BUTTON).await;
        self.wait_for_border(BorderState::Error).await
    }

    async fn enter_and_observe(&mut self, value: &str) -> FormObservation {
        self.tap(FIELD).await;
        self.shell(&["input", "text", value]).await;
        self.wait_for_value(value).await
    }

    async fn submit_and_observe(&mut self) -> FormObservation {
        self.tap(BUTTON).await;
        self.wait_for_greeting().await
    }
}

impl AndroidGreetingDriver {
    async fn ensure_built(&self) -> Result<PathBuf, TaskError> {
        use futures_util::lock::Mutex;
        static APK: Mutex<Option<PathBuf>> = Mutex::new(None);
        let mut cache = APK.lock().await;
        if let Some(apk) = &*cache {
            return Ok(apk.clone());
        }
        let workspace = Path::new(env!("EWE_GREETING_WORKSPACE"));
        let root = std::env::var_os("EWE_GREETING_ANDROID_FIXTURE").map_or_else(
            || std::env::temp_dir().join("ewe-greeting-android-fixture"),
            PathBuf::from,
        );
        let mobile = root.join("mobile-android");
        if !mobile.is_dir() {
            let source = workspace.join("mobile/android");
            let destination = mobile.clone();
            blocking::unblock(move || {
                let status = std::process::Command::new("/usr/bin/rsync")
                    .args(["-a", "--exclude", "build", "--exclude", ".gradle"])
                    .arg(format!("{}/", source.display()))
                    .arg(&destination)
                    .status()?;
                if !status.success() {
                    return Err(std::io::Error::other(format!("rsync exited with {status}")));
                }
                Ok::<(), std::io::Error>(())
            })
            .await
            .map_err(TaskError::operation)?;
        }
        let app = root.join("app");
        if app.exists() {
            fs::remove_dir_all(&app).map_err(TaskError::operation)?;
        }
        let sources = app.join("src/main");
        let kotlin = sources.join("kotlin");
        fs::create_dir_all(&kotlin).map_err(TaskError::operation)?;
        fs::create_dir_all(sources.join("assets")).map_err(TaskError::operation)?;
        let settings = format!(
            "pluginManagement {{ repositories {{ google(); mavenCentral(); gradlePluginPortal() }} }}\n\
             dependencyResolutionManagement {{ repositories {{ google(); mavenCentral() }} }}\n\
             rootProject.name = \"GreetingHost\"\n\
             includeBuild(\"{}\") {{\n    dependencySubstitution {{\n        substitute(module(\"ewe.fixture:ui\")).using(project(\":ui\"))\n    }}\n}}\n",
            mobile.display()
        );
        for (path, bytes) in [
            (app.join("settings.gradle.kts"), settings.into_bytes()),
            (
                app.join("build.gradle.kts"),
                include_bytes!("../../app/android/build.gradle.kts").to_vec(),
            ),
            (
                app.join("gradle.properties"),
                include_bytes!("../../app/android/gradle.properties").to_vec(),
            ),
            (
                sources.join("AndroidManifest.xml"),
                include_bytes!("../../app/android/AndroidManifest.xml").to_vec(),
            ),
            (
                kotlin.join("MainActivity.kt"),
                include_bytes!("../../app/android/MainActivity.kt").to_vec(),
            ),
        ] {
            fs::write(path, bytes).map_err(TaskError::operation)?;
        }
        let prepared = prepared_mobile::prepare(&self.ctx, FixtureTarget::Android).await?;
        copy_prepared(&prepared, &sources).await?;
        let theme = shared::application::greeting_theme().native_manifest();
        fs::write(sources.join("assets/theme.json"), theme).map_err(TaskError::operation)?;
        let apk = app.join("build/outputs/apk/debug/GreetingHost-debug.apk");
        let gradle =
            env::var_os("EWE_GRADLE_BIN").map_or_else(|| PathBuf::from("gradle"), PathBuf::from);
        self.ctx
            .exec(
                ProcessCommand::new(gradle)
                    .current_dir(&app)
                    .arg("--console=plain")
                    .arg("-PeweFixtureSuffix=.greeting")
                    .arg("assembleDebug"),
            )
            .await?;
        *cache = Some(apk.clone());
        Ok(apk)
    }

    fn session(&mut self) -> &mut AndroidSession {
        self.session
            .as_mut()
            .expect("open the greeting emulator before the next step")
    }

    async fn observation(&mut self, phase: &str) -> FormObservation {
        let session = self.session();
        let screen = session.screen();
        let observed = screen
            .observe_named(&session.report, &[FIELD, BUTTON], None)
            .await
            .expect("observe the greeting form");
        let field = observed
            .elements
            .get(FIELD)
            .expect("observe the name field")
            .clone();
        let button = observed
            .elements
            .get(BUTTON)
            .expect("observe the submit button")
            .clone();
        let png = screen
            .screenshot()
            .await
            .expect("capture the greeting form");
        if let Some(directory) = env::var_os("EWE_GREETING_CAPTURES") {
            let directory = PathBuf::from(directory);
            fs::create_dir_all(&directory).expect("create the greeting capture directory");
            fs::write(directory.join(format!("android-{phase}.png")), &png)
                .expect("save the Android greeting capture");
        }
        FormObservation {
            value: field.text,
            field_bottom: f64::from(field.bounds[3]),
            button_top: f64::from(button.bounds[1]),
            border: border(&png, field.bounds),
            greeting: None,
        }
    }

    async fn tap(&mut self, id: &str) {
        let session = self.session();
        let screen = session.screen();
        let observed = screen
            .observe_named(&session.report, &[id], None)
            .await
            .expect("observe the control to tap");
        let bounds = observed.elements[id].bounds;
        let x = i32::midpoint(bounds[0], bounds[2]);
        let y = i32::midpoint(bounds[1], bounds[3]);
        drop(screen);
        self.shell(&["input", "tap", &x.to_string(), &y.to_string()])
            .await;
    }

    async fn shell(&mut self, args: &[&str]) {
        let session = self.session();
        let screen = session.screen();
        screen
            .shell(args)
            .await
            .expect("run the Android input command");
    }

    async fn wait_for_border(&mut self, expected: BorderState) -> FormObservation {
        let deadline = Instant::now() + Duration::from_secs(30);
        loop {
            let observed = self.observation("empty").await;
            if observed.border == expected {
                return observed;
            }
            if Instant::now() >= deadline {
                panic!(
                    "The Android field border is {:?}, not {expected:?}",
                    observed.border
                );
            }
            self.sleep().await;
        }
    }

    async fn wait_for_value(&mut self, value: &str) -> FormObservation {
        let deadline = Instant::now() + Duration::from_secs(30);
        loop {
            let observed = self.observation("value").await;
            if observed.value == value && observed.border == BorderState::Neutral {
                return observed;
            }
            if Instant::now() >= deadline {
                panic!(
                    "The Android field shows {:?} with border {:?}, not {value:?} neutral",
                    observed.value, observed.border
                );
            }
            self.sleep().await;
        }
    }

    async fn wait_for_greeting(&mut self) -> FormObservation {
        let deadline = Instant::now() + Duration::from_secs(30);
        loop {
            let greeting = {
                let session = self.session();
                let screen = session.screen();
                screen
                    .observe_named(&session.report, &[GREETING], None)
                    .await
                    .ok()
                    .and_then(|observed| {
                        observed
                            .elements
                            .get(GREETING)
                            .filter(|element| element.text.starts_with("hello stranger, "))
                            .map(|element| element.text.clone())
                    })
            };
            if let Some(greeting) = greeting {
                let png = {
                    let session = self.session();
                    let screen = session.screen();
                    screen
                        .screenshot()
                        .await
                        .expect("capture the greeting modal")
                };
                if let Some(directory) = env::var_os("EWE_GREETING_CAPTURES") {
                    let directory = PathBuf::from(directory);
                    fs::create_dir_all(&directory).expect("create the greeting capture directory");
                    fs::write(directory.join("android-greeting.png"), png)
                        .expect("save the Android greeting capture");
                }
                return FormObservation {
                    value: String::new(),
                    field_bottom: 0.0,
                    button_top: 0.0,
                    border: BorderState::Neutral,
                    greeting: Some(greeting),
                };
            }
            if Instant::now() >= deadline {
                panic!("The Android greeting modal did not open");
            }
            self.sleep().await;
        }
    }

    async fn sleep(&self) {
        foundation_ui_native::tasks::device::sleep(&self.ctx, Duration::from_millis(150))
            .await
            .expect("wait for the next Android observation");
    }
}

struct AndroidSession {
    _server: foundation_ui_native::test_infrastructure::ServerStub,
    ctx: TaskContext,
    adb: ProcessCommand,
    options: Options,
    report: String,
    installed: android::InstalledPackage,
    reverse: android::ReverseForward,
}

impl AndroidSession {
    fn screen(&self) -> Screen<'_> {
        Screen::configured(&self.ctx, self.adb.clone(), PACKAGE, &self.options)
            .expect("configure the Android screen observer")
    }

    async fn close(self) -> TaskResult {
        let cleanup = self.reverse.close().await;
        foundation_ui_native::tasks::device::cleanup(cleanup, self.installed.close().await)
    }
}

fn border(png: &[u8], bounds: [i32; 4]) -> BorderState {
    let image = image::load_from_memory_with_format(png, image::ImageFormat::Png)
        .expect("decode the Android capture")
        .to_rgb8();
    let x = u32::try_from(bounds[0].saturating_add(2)).unwrap_or(0);
    let y = u32::try_from(i32::midpoint(bounds[1], bounds[3])).unwrap_or(0);
    if x >= image.width() || y >= image.height() {
        panic!(
            "The Android field bounds {bounds:?} lie outside the {}x{} capture",
            image.width(),
            image.height()
        );
    }
    let pixel = image.get_pixel(x, y).0;
    if near(pixel, RED) {
        BorderState::Error
    } else if near(pixel, NEUTRAL) {
        BorderState::Neutral
    } else {
        panic!("The Android field border has unexpected color {pixel:?}");
    }
}

fn near(actual: [u8; 3], expected: [u8; 3]) -> bool {
    actual
        .iter()
        .zip(expected)
        .all(|(actual, expected)| actual.abs_diff(expected) <= 32)
}
