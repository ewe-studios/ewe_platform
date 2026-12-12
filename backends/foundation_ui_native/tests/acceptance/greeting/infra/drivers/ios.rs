//! Observe and drive the greeting form on the iPhone simulator.

use std::{
    collections::VecDeque,
    fs,
    path::{Path, PathBuf},
    pin::Pin,
    process::Command,
    sync::{Arc, Mutex, PoisonError},
};

use foundation_context::Ctx;
use foundation_core::env as host_env;
use foundation_tasks::{TaskContext, TaskEnv, TaskError, TaskResult};
use foundation_testing::http::{HttpResponse, TestHttpServer};
use foundation_ui_native::tasks::{device::ios::Simulator, fixture::FixtureTarget, NativeBuildEnv};
use foundation_ui_native::test_infrastructure::ServerStub;

use super::prepared_mobile;
use crate::{
    protocol::{BorderState, FormObservation, GreetingProtocol},
    shared, PreparationError, PrepareGreeting,
};

const SIMULATOR: &str = "platform=iOS Simulator,id=D2FD93BD-F247-4A7D-B610-1F6C05B6C56C";

pub(crate) struct IosGreetingDriver {
    destination: String,
    ctx: TaskContext,
    artifacts: Option<PathBuf>,
    session: Option<IosSession>,
}

impl Default for IosGreetingDriver {
    fn default() -> Self {
        Self {
            destination: std::env::var("EWE_GREETING_IOS_DESTINATION")
                .unwrap_or_else(|_| SIMULATOR.to_owned()),
            ctx: task_context(),
            artifacts: None,
            session: None,
        }
    }
}

impl PrepareGreeting for IosGreetingDriver {
    async fn prepare(&mut self) -> Result<(), PreparationError> {
        self.artifacts = Some(prepared_mobile::prepare(&self.ctx, FixtureTarget::Ios).await?);
        Ok(())
    }

    async fn finish(&mut self) {
        let Some(mut session) = self.session.take() else {
            return;
        };
        session
            .commands
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push_back("finish".into());
        if let Some(done) = session.done.take() {
            let _ = done.try_send(());
        }
        if let Some(runner) = session.runner.take() {
            match runner.await {
                Ok(()) => {}
                Err(error) => panic!("complete the iOS greeting test: {error}"),
            }
        }
        if let Some(directory) = std::env::var_os("EWE_GREETING_CAPTURES").map(PathBuf::from) {
            export_attachments(&session.result, &directory);
        }
    }
}

impl GreetingProtocol for IosGreetingDriver {
    async fn open_and_observe(&mut self) -> FormObservation {
        assert!(
            self.session.is_none(),
            "start one greeting simulator per case"
        );
        let artifacts = self
            .artifacts
            .as_ref()
            .expect("prepare the iOS artifact directory")
            .clone();
        let workspace = Path::new(env!("EWE_GREETING_WORKSPACE"));
        let root = stage_fixture(workspace, &artifacts);

        let (observations, received) = async_channel::unbounded();
        let commands = Arc::new(Mutex::new(VecDeque::new()));
        let queue = Arc::clone(&commands);
        let mailbox = TestHttpServer::with_response(move |request| {
            let path = request.path.url.as_str();
            if path == "/next" {
                let command = queue
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .pop_front()
                    .unwrap_or_else(|| "wait".into());
                return HttpResponse::ok(command);
            }
            if let Some(rest) = path.strip_prefix("/observed-") {
                let Some((phase, payload)) = rest.split_once('/') else {
                    return HttpResponse::status(400, "Missing observation phase");
                };
                let Some(observed) = hex::decode(payload)
                    .ok()
                    .and_then(|bytes| serde_json::from_slice::<IosObservation>(&bytes).ok())
                else {
                    return HttpResponse::status(400, "Invalid observation");
                };
                eprintln!("greeting iOS observation {phase}: {observed:?}");
                let _ = observations.send_blocking(observed);
                return HttpResponse::ok("recorded");
            }
            if path == "/finished" {
                return HttpResponse::ok("finished");
            }
            HttpResponse::status(404, "Not found")
        });
        let address = mailbox.url("");
        let (server, endpoint) = start_server().await;

        let project = root.join("GreetingHost.xcodeproj");
        let derived_data = std::env::var_os("EWE_GREETING_IOS_BUILD").map_or_else(
            || std::env::temp_dir().join("ewe-greeting-ios-build"),
            PathBuf::from,
        );
        fs::create_dir_all(&derived_data).expect("create the iOS derived data directory");
        let result = unique_result_path(workspace);
        let simulator = Simulator::new(self.ctx.clone(), self.destination.clone());
        let mut command = simulator.test_command(
            &project,
            "GreetingHost",
            "RenderTests/RenderTests/testGreeting",
            &derived_data,
            &result,
        );
        if std::env::var_os("DEVELOPER_DIR").is_none() {
            command = command.env(
                "DEVELOPER_DIR",
                "/Applications/Xcode.app/Contents/Developer",
            );
        }
        let command = command
            .env("TEST_RUNNER_EWE_GREETING_MAILBOX", address)
            .env("TEST_RUNNER_EWE_GREETING_ENDPOINT", endpoint);
        let (done, finished) = async_channel::bounded::<()>(1);
        let runner = Box::pin(simulator.supervise(command, async move {
            finished
                .recv()
                .await
                .map_err(|error| TaskError::operation(error.to_string()))?;
            Ok(())
        }));
        self.session = Some(IosSession {
            _mailbox: mailbox,
            _server: server,
            commands,
            observations: received,
            done: Some(done),
            runner: Some(runner),
            result,
        });
        self.request("open").await
    }

    async fn submit_empty_and_observe(&mut self) -> FormObservation {
        self.request("submit-empty").await
    }

    async fn enter_and_observe(&mut self, value: &str) -> FormObservation {
        use base64::Engine as _;
        let encoded = base64::engine::general_purpose::STANDARD.encode(value.as_bytes());
        self.request(&format!("enter:{encoded}")).await
    }

    async fn submit_and_observe(&mut self) -> FormObservation {
        self.request("submit-value").await
    }
}

impl IosGreetingDriver {
    async fn request(&mut self, command: &str) -> FormObservation {
        let session = self
            .session
            .as_mut()
            .expect("open the greeting simulator before the next step");
        session
            .commands
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push_back(command.to_owned());
        let observations = &session.observations;
        let runner = session
            .runner
            .as_mut()
            .expect("run the greeting simulator test");
        let outcome = futures_lite::future::race(async { Ok(observations.recv().await) }, async {
            Err(runner.as_mut().await)
        })
        .await;
        match outcome {
            Ok(Ok(observed)) => observed.into_form(),
            Ok(Err(error)) => panic!("receive the iOS greeting observation: {error}"),
            Err(result) => {
                session.runner = None;
                result.expect("complete the iOS simulator test");
                panic!("the iOS runner exited before observing the greeting");
            }
        }
    }
}

struct IosSession {
    _mailbox: TestHttpServer,
    _server: ServerStub,
    commands: Arc<Mutex<VecDeque<String>>>,
    observations: async_channel::Receiver<IosObservation>,
    done: Option<async_channel::Sender<()>>,
    runner: Option<Pin<Box<dyn std::future::Future<Output = TaskResult> + Send>>>,
    result: PathBuf,
}

impl Drop for IosSession {
    fn drop(&mut self) {
        if let Some(done) = self.done.take() {
            let _ = done.try_send(());
        }
    }
}

#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct IosObservation {
    value: String,
    field_bottom: f64,
    button_top: f64,
    border: String,
    greeting: Option<String>,
}

impl IosObservation {
    fn into_form(self) -> FormObservation {
        FormObservation {
            value: self.value,
            field_bottom: self.field_bottom,
            button_top: self.button_top,
            border: match self.border.as_str() {
                "error" => BorderState::Error,
                _ => BorderState::Neutral,
            },
            greeting: self.greeting,
        }
    }
}

fn stage_fixture(workspace: &Path, artifacts: &Path) -> PathBuf {
    assert!(
        artifacts.join("EweGreetingCore.swift").is_file()
            && artifacts.join("EweCoreFFI.xcframework").is_dir(),
        "Missing EweGreetingCore.swift or EweCoreFFI.xcframework in {}.",
        artifacts.display(),
    );
    let root = std::env::var_os("EWE_GREETING_IOS_FIXTURE").map_or_else(
        || std::env::temp_dir().join("ewe-greeting-ios-fixture"),
        PathBuf::from,
    );
    if root.exists() {
        fs::remove_dir_all(&root).expect("clear the previous iOS fixture");
    }
    let package = root.join("EwePackage");
    fs::create_dir_all(package.join(".build-inputs")).expect("create the iOS package staging area");
    fs::copy(
        workspace.join("Package.swift"),
        package.join("Package.swift"),
    )
    .expect("stage the Swift package manifest");
    fs::copy(
        artifacts.join("EweGreetingCore.swift"),
        root.join("EweGreetingCore.swift"),
    )
    .expect("read EweGreetingCore.swift from the prepared iOS artifacts");
    ditto(
        &workspace.join("mobile/ios"),
        &package.join("mobile/ios"),
        "Swift package sources",
    );
    ditto(
        &artifacts.join("EweCoreFFI.xcframework"),
        &package.join(".build-inputs/EweCoreFFI.xcframework"),
        "prepared simulator framework",
    );
    fs::write(
        root.join("theme.json"),
        shared::application::greeting_theme().native_manifest(),
    )
    .expect("write the greeting native theme");
    fs::write(
        root.join("App.swift"),
        include_bytes!("../../app/ios/App.swift"),
    )
    .expect("write the greeting app");
    fs::write(
        root.join("RenderTests.swift"),
        include_bytes!("../../ios/RenderTests.swift"),
    )
    .expect("write the greeting UI test");
    let project = root.join("GreetingHost.xcodeproj");
    let schemes = project.join("xcshareddata/xcschemes");
    fs::create_dir_all(&schemes).expect("create the project schemes directory");
    fs::write(
        schemes.join("GreetingHost.xcscheme"),
        include_bytes!("../../ios/GreetingHost.xcscheme"),
    )
    .expect("write the fixture scheme");
    fs::write(
        project.join("project.pbxproj"),
        include_bytes!("../../ios/project.pbxproj"),
    )
    .expect("write the fixture project");
    root
}

fn ditto(source: &Path, destination: &Path, what: &str) {
    let status = Command::new("/usr/bin/ditto")
        .arg(source)
        .arg(destination)
        .status()
        .unwrap_or_else(|error| panic!("stage the {what}: {error}"));
    assert!(status.success(), "stage the {what}: {status}");
}

fn export_attachments(result: &Path, output: &Path) {
    if !result.exists() {
        eprintln!(
            "The iOS result bundle {} is missing; no captures were exported",
            result.display()
        );
        return;
    }
    let directory = output.join("ios");
    fs::create_dir_all(&directory).expect("create the iOS capture directory");
    let mut command = Command::new("xcrun");
    command
        .args(["xcresulttool", "export", "attachments", "--path"])
        .arg(result)
        .arg("--output-path")
        .arg(&directory)
        .args(["--filter", "EweGreeting*"]);
    if std::env::var_os("DEVELOPER_DIR").is_none() {
        command.env(
            "DEVELOPER_DIR",
            "/Applications/Xcode.app/Contents/Developer",
        );
    }
    let status = command.status().expect("export the iOS greeting captures");
    assert!(
        status.success(),
        "Xcode did not export the greeting captures"
    );
}

fn unique_result_path(workspace: &Path) -> PathBuf {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let sequence = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let path = workspace
        .join(".artefacts/greeting/results")
        .join(format!("ios-{}-{sequence}.xcresult", std::process::id()));
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("create the iOS result directory");
    }
    path
}

async fn start_server() -> (ServerStub, String) {
    let ctx = Ctx::host();
    foundation_core::env::install(&ctx, foundation_core::env::system)
        .expect("install the fixture effects");
    ctx.store(foundation_ui_runtime::view::ViewIds::range(1, u32::MAX));
    let server = blocking::unblock(move || ServerStub::start(ctx, None))
        .await
        .expect("start the fixture server");
    shared::register_index(&server, "bundle.tools.js");
    let (_, actions) = shared::application::action_registry();
    server
        .register_actions(actions)
        .expect("register the greeting actions");
    let endpoint = server.endpoint().to_owned();
    (server, endpoint)
}

fn task_context() -> TaskContext {
    let root = Ctx::host();
    host_env::install(&root, host_env::system).expect("install native task effects");
    root.store(TaskEnv::native(&root));
    root.store(NativeBuildEnv::from_workspace());
    TaskContext::new(root)
}
