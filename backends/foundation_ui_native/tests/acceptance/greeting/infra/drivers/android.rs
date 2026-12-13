//! Drive the greeting form on the Android emulator.

use std::{
    env, fs,
    path::{Path, PathBuf},
    time::Duration,
};

use foundation_context::Ctx;
use foundation_core::env as host_env;
use foundation_mobile::inspection::{classify_border_color, sample_left_border};
use foundation_tasks::{ProcessCommand, TaskContext, TaskEnv, TaskError};
use foundation_ui_native::tasks::{
    device::{android, Options},
    fixture::{copy_prepared, FixtureTarget},
    NativeBuildEnv,
};

use crate::infra::shared::mobile;
use crate::{
    app,
    protocol::{BorderState, FormObservation, GreetingProtocol},
    spec::{PreparationError, PrepareGreeting},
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
    session: Option<android::ApplicationSession>,
    server: Option<foundation_ui_native::infrastructure::testing::ServerStub>,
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
            server: None,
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
            foundation_ui_native::infrastructure::testing::ServerStub::start(ctx, None)
        })
        .await
        .expect("start the fixture server");
        app::server::register_index(&server, "bundle.tools.js");
        let (_, actions) = app::application::action_registry();
        server
            .register_actions(actions)
            .expect("register the greeting actions");
        let endpoint = server.endpoint().to_owned();
        let installed = android::ApplicationSession::open(
            &self.ctx,
            self.adb.clone(),
            &self.options,
            apk,
            PACKAGE,
            Some(&endpoint),
        )
        .await
        .expect("install the greeting client and connect the service");
        self.session = Some(
            installed
                .launch_component(
                    &format!("{PACKAGE}/{ACTIVITY}"),
                    &[("server", endpoint.as_str()), ("actions", "greeting_form")],
                )
                .await
                .expect("launch the greeting client"),
        );
        self.server = Some(server);
        self.form("open", |_| true).await
    }

    async fn submit_empty_and_observe(&mut self) -> FormObservation {
        self.session().tap_named(BUTTON).await.expect("tap Submit");
        self.form("empty", |form| form.border == BorderState::Error)
            .await
    }

    async fn enter_and_observe(&mut self, value: &str) -> FormObservation {
        self.session()
            .tap_named(FIELD)
            .await
            .expect("tap the name field");
        self.session()
            .screen()
            .shell(&["input", "text", value])
            .await
            .expect("enter the name");
        self.form("value", |form| {
            form.value == value && form.border == BorderState::Neutral
        })
        .await
    }

    async fn submit_and_observe(&mut self) -> FormObservation {
        self.session().tap_named(BUTTON).await.expect("tap Submit");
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
        for (path, bytes) in [
            (
                app.join("settings.gradle.kts"),
                include_bytes!("../../app/android/settings.gradle.kts").to_vec(),
            ),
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
        let prepared = mobile::prepare(&self.ctx, FixtureTarget::Android).await?;
        copy_prepared(&prepared, &sources).await?;
        let theme = app::theme::greeting_theme().native_manifest();
        fs::write(sources.join("assets/theme.json"), theme).map_err(TaskError::operation)?;
        let gradle =
            env::var_os("EWE_GRADLE_BIN").map_or_else(|| PathBuf::from("gradle"), PathBuf::from);
        let apk = android::build_apk_with(
            &self.ctx,
            ProcessCommand::new(gradle).arg(format!("-PeweAndroidLibrary={}", mobile.display())),
            &app,
            ".greeting",
            Path::new("build/outputs/apk/debug/GreetingHost-debug.apk"),
        )
        .await?;
        *cache = Some(apk.clone());
        Ok(apk)
    }

    fn session(&self) -> &android::ApplicationSession {
        self.session.as_ref().expect("open the greeting emulator")
    }

    async fn form(
        &self,
        phase: &str,
        accept: impl Fn(&FormObservation) -> bool,
    ) -> FormObservation {
        let (observed, image) = self
            .session()
            .wait_for_capture(
                &[FIELD, BUTTON],
                Duration::from_secs(30),
                |observed, png| {
                    let field = &observed.elements[FIELD];
                    let button = &observed.elements[BUTTON];
                    let pixel =
                        sample_left_border(png, field.bounds, 2).map_err(TaskError::operation)?;
                    let colors = [(BorderState::Error, RED), (BorderState::Neutral, NEUTRAL)];
                    let border = classify_border_color(pixel, &colors).ok_or_else(|| {
                        TaskError::operation(format!(
                            "The field border has an unknown color {pixel:?}"
                        ))
                    })?;
                    let form = FormObservation {
                        value: field.text.clone(),
                        field_bottom: f64::from(field.bounds[3]),
                        button_top: f64::from(button.bounds[1]),
                        border,
                        greeting: None,
                    };
                    Ok(accept(&form).then_some(form))
                },
            )
            .await
            .expect("observe the greeting form");
        save_capture(phase, &image);
        observed
    }

    async fn wait_for_greeting(&self) -> FormObservation {
        let (greeting, image) = self
            .session()
            .wait_for_capture(&[GREETING], Duration::from_secs(30), |observation, _| {
                let text = &observation.elements[GREETING].text;
                Ok((!text.is_empty()).then(|| text.clone()))
            })
            .await
            .expect("observe the greeting modal");
        save_capture("greeting", &image);
        FormObservation {
            value: String::new(),
            field_bottom: 0.0,
            button_top: 0.0,
            border: BorderState::Neutral,
            greeting: Some(greeting),
        }
    }
}

fn save_capture(phase: &str, image: &[u8]) {
    if let Some(directory) = env::var_os("EWE_GREETING_CAPTURES") {
        let directory = PathBuf::from(directory);
        fs::create_dir_all(&directory).expect("create the greeting capture directory");
        fs::write(directory.join(format!("android-{phase}.png")), image)
            .expect("save the Android greeting capture");
    }
}
