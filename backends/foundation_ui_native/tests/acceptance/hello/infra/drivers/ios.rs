//! Observe the shared frame in an iOS simulator through `XCTest`.

use std::{
    fs,
    path::{Path, PathBuf},
    pin::Pin,
    process::Command,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
};

use super::{
    prepared_mobile,
    server_driver::{IndexRepresentation, RemoteApplication},
    shared::{self, application::IndexView},
    HelloObservation, HelloProtocol, PreparationError, PrepareHello, RemoteObservation,
};
use foundation_context::Ctx;
use foundation_core::env as host_env;
use foundation_tasks::{TaskContext, TaskEnv, TaskError, TaskResult};
use foundation_testing::http::{HttpResponse, TestHttpServer};
use foundation_ui_native::tasks::{
    device::ios::{destination_id, Simulator},
    fixture::{lock_prepared, FixtureTarget},
    NativeBuildEnv,
};
use foundation_ui_native::test_infrastructure::ServerStub;

pub(super) struct IosDriver {
    destination: String,
    ctx: TaskContext,
    artifacts: Option<SimulatorArtifacts>,
    _fixture: Option<SimulatorFixture>,
}

impl IosDriver {
    pub(super) fn new() -> Self {
        let destination = std::env::var("EWE_IOS_DESTINATION")
            .unwrap_or_else(|_| "platform=iOS Simulator,name=iPhone 17e".to_owned());
        Self {
            destination,
            ctx: task_context(),
            artifacts: None,
            _fixture: None,
        }
    }
}

impl PrepareHello for IosDriver {
    async fn prepare(&mut self) -> Result<(), PreparationError> {
        self.artifacts = Some(SimulatorArtifacts::prepare(&self.ctx).await?);
        Ok(())
    }
}

impl HelloProtocol for IosDriver {
    async fn open_and_observe(&mut self) -> HelloObservation {
        let destination = self.destination.clone();
        let fixture = self
            .artifacts
            .as_ref()
            .expect("prepare the iOS fixture")
            .stage(String::new(), "http://127.0.0.1:0/".into())
            .await;
        let observation = observe_simulator(&self.ctx, &fixture, &destination)
            .await
            .unwrap_or_else(|error| panic!("{error}"));
        self._fixture = Some(fixture);
        observation
    }
}

struct SimulatorFixture(Option<tempfile::TempDir>);

impl SimulatorFixture {
    fn path(&self) -> &Path {
        self.0.as_ref().expect("fixture remains open").path()
    }

    fn preserve(&mut self) {
        if let Some(fixture) = self.0.take() {
            let preserved = fixture.keep();
            eprintln!("Preserved iOS simulator fixture at {}", preserved.display());
        }
    }
}

impl Drop for SimulatorFixture {
    fn drop(&mut self) {
        if std::thread::panicking() {
            self.preserve();
        }
    }
}

struct SimulatorArtifacts {
    path: PathBuf,
    managed: bool,
}

impl SimulatorArtifacts {
    async fn prepare(ctx: &TaskContext) -> Result<Self, TaskError> {
        if let Some(path) = std::env::var_os("EWE_HELLO_IOS_ARTIFACTS").map(PathBuf::from) {
            return blocking::unblock(move || {
                if !path.join("EweHelloCore.swift").is_file()
                    || !path.join("EweCoreFFI.xcframework").is_dir()
                {
                    return Err(TaskError::operation(format!(
                        "Missing EweHelloCore.swift or EweCoreFFI.xcframework in {}",
                        path.display()
                    )));
                }
                Ok(Self {
                    path,
                    managed: false,
                })
            })
            .await;
        }
        let path = prepared_mobile::prepare(ctx, FixtureTarget::Ios).await?;
        Ok(Self {
            path,
            managed: true,
        })
    }

    async fn stage(&self, endpoint: String, mailbox: String) -> SimulatorFixture {
        let _lock = if self.managed {
            Some(
                lock_prepared(&self.path)
                    .await
                    .expect("lock the prepared iOS artifacts"),
            )
        } else {
            None
        };
        let path = self.path.clone();
        blocking::unblock(move || stage_fixture(&path, &endpoint, &mailbox)).await
    }
}

fn stage_fixture(artifacts: &Path, endpoint: &str, mailbox: &str) -> SimulatorFixture {
    let workspace = Path::new(env!("EWE_HELLO_WORKSPACE"));
    let artefacts = workspace.join(".artefacts/hello");
    fs::create_dir_all(&artefacts).expect("create the Hello artefact directory");
    let fixture = tempfile::Builder::new()
        .prefix("ios-frame-host-")
        .tempdir_in(artefacts)
        .expect("create the iOS fixture in the worktree");
    let root = fixture.path();
    prepare_application(workspace, artifacts, root);
    let project = root.join("FrameHost.xcodeproj");
    let schemes = project.join("xcshareddata/xcschemes");
    fs::create_dir_all(&schemes).expect("create the project schemes directory");
    fs::write(
        schemes.join("FrameHost.xcscheme"),
        include_bytes!("../../ios/FrameHost.xcscheme"),
    )
    .expect("write the fixture scheme");
    fs::write(
        project.join("project.pbxproj"),
        include_bytes!("../../ios/project.pbxproj"),
    )
    .expect("write the fixture project");
    fs::write(
        root.join("App.swift"),
        include_bytes!("../../app/ios/App.swift"),
    )
    .expect("write the fixture app");
    let test = include_str!("../../ios/RenderTests.swift")
        .replace("__HELLO_ENDPOINT__", endpoint)
        .replace("__HELLO_MAILBOX__", mailbox);
    fs::write(root.join("RenderTests.swift"), test).expect("write the fixture UI test");
    SimulatorFixture(Some(fixture))
}

fn prepare_application(workspace: &Path, artifacts: &Path, root: &Path) {
    assert!(
        artifacts.join("EweHelloCore.swift").is_file()
            && artifacts.join("EweCoreFFI.xcframework").is_dir(),
        "Missing EweHelloCore.swift or EweCoreFFI.xcframework in {}.",
        artifacts.display(),
    );
    let package = root.join("EwePackage");
    fs::create_dir_all(package.join(".build-inputs")).expect("create the iOS package staging area");
    fs::copy(
        workspace.join("Package.swift"),
        package.join("Package.swift"),
    )
    .expect("stage the Swift package manifest");
    fs::copy(
        artifacts.join("EweHelloCore.swift"),
        root.join("EweHelloCore.swift"),
    )
    .expect("read EweHelloCore.swift from the selected iOS artifact directory");
    for (source, target) in [
        (workspace.join("mobile/ios"), package.join("mobile/ios")),
        (
            workspace.join("desktop/macos/Sources"),
            package.join("desktop/macos/Sources"),
        ),
    ] {
        let status = Command::new("/usr/bin/ditto")
            .arg(source)
            .arg(target)
            .status()
            .expect("stage the iOS package contents");
        assert!(status.success(), "stage the iOS package contents: {status}");
    }
    let framework = artifacts
        .join("EweCoreFFI.xcframework")
        .canonicalize()
        .expect("read EweCoreFFI.xcframework from the selected iOS artifact directory");
    let status = Command::new("/usr/bin/ditto")
        .arg(framework)
        .arg(package.join(".build-inputs/EweCoreFFI.xcframework"))
        .status()
        .expect("copy the prepared simulator framework");
    assert!(
        status.success(),
        "copy the prepared simulator framework: {status}"
    );
    fs::write(
        root.join("theme.json"),
        shared::application::hello_theme().native_manifest(),
    )
    .expect("write the shared native theme");
}

async fn observe_simulator(
    ctx: &TaskContext,
    fixture: &SimulatorFixture,
    destination: &str,
) -> Result<HelloObservation, String> {
    let root = fixture.path();
    let result = root.join("Render.xcresult");
    let simulator = Simulator::new(ctx.clone(), destination);
    let command = simulator.test_command(
        &root.join("FrameHost.xcodeproj"),
        "FrameHost",
        "RenderTests/RenderTests/testObserveRenderedText",
        &root.join("build"),
        &result,
    );
    simulator
        .run(command)
        .await
        .map_err(|error| format!("the simulator observation failed: {error}"))?;

    let observation = export_attachment(&root.join("text"), &result, "EweRenderedText*");
    if let Some(output) = std::env::var_os("EWE_HELLO_CAPTURES") {
        let output = PathBuf::from(output);
        fs::create_dir_all(&output).expect("create the capture directory");
        fs::copy(
            export_attachment(&root.join("screenshot"), &result, "EweRenderedScreen*"),
            output.join("hello-ios.png"),
        )
        .expect("save the iOS host screenshot");
    }

    if let Some(output) = std::env::var_os("EWE_HELLO_DEMO_APPS") {
        let output = PathBuf::from(output);
        fs::create_dir_all(&output).expect("create the demonstration app directory");
        let status = Command::new("/usr/bin/ditto")
            .arg(root.join("build/Build/Products/Debug-iphonesimulator/FrameHost.app"))
            .arg(output.join("FrameHost-ios.app"))
            .status()
            .expect("preserve the iOS app for the live demonstration");
        assert!(status.success(), "Xcode's demonstration app copy failed");
    }

    Ok(HelloObservation {
        text: fs::read_to_string(observation).expect("read the visible text"),
        native_window: false,
    })
}

fn export_attachment(directory: &Path, result: &Path, filter: &str) -> PathBuf {
    let status = Command::new("xcrun")
        .args(["xcresulttool", "export", "attachments", "--path"])
        .arg(result)
        .arg("--output-path")
        .arg(directory)
        .args(["--filter", filter])
        .status()
        .expect("export the simulator observation");
    assert!(status.success(), "Xcode did not export the observation");

    let exported: Vec<_> = fs::read_dir(directory)
        .expect("read the exported attachments")
        .map(|entry| entry.expect("read the attachment").path())
        .filter(|path| path.file_name().is_some_and(|name| name != "manifest.json"))
        .collect();
    let [observation] = exported.as_slice() else {
        panic!("expected one attachment matching {filter}, got {exported:?}");
    };
    observation.clone()
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct Greetings {
    local_text: String,
    server_text: String,
    local_top: f64,
    server_top: f64,
    window_identifier: Option<String>,
    window_bounds: [f64; 4],
}

pub(super) struct RemoteIosDriver {
    ctx: TaskContext,
    prepared: Option<(String, SimulatorArtifacts)>,
    session: Option<SimulatorSession>,
    _finished_fixture: Option<SimulatorFixture>,
}

impl Default for RemoteIosDriver {
    fn default() -> Self {
        Self {
            ctx: task_context(),
            prepared: None,
            session: None,
            _finished_fixture: None,
        }
    }
}

type SimulatorRunner = Pin<Box<dyn std::future::Future<Output = TaskResult> + Send>>;

struct SimulatorSession {
    _mailbox: TestHttpServer,
    observations: async_channel::Receiver<Greetings>,
    finished: Arc<AtomicBool>,
    runner: Option<SimulatorRunner>,
    done: Option<async_channel::Sender<()>>,
    fixture: Option<SimulatorFixture>,
}

impl Drop for SimulatorSession {
    fn drop(&mut self) {
        self.finished.store(true, Ordering::Release);
        if let Some(done) = self.done.take() {
            let _ = done.try_send(());
        }
    }
}

impl PrepareHello for RemoteIosDriver {
    async fn prepare(&mut self) -> Result<(), PreparationError> {
        let destination = std::env::var("EWE_IOS_DESTINATION").map_err(|_| {
            TaskError::operation("Set EWE_IOS_DESTINATION to a simulator destination with an id")
        })?;
        destination_id(&destination)?;
        let artifacts = SimulatorArtifacts::prepare(&self.ctx).await?;
        self.prepared = Some((destination, artifacts));
        Ok(())
    }
}

impl RemoteApplication for RemoteIosDriver {
    async fn configure(server: &ServerStub, index: IndexView) -> IndexRepresentation {
        shared::register_index(server, index, false);
        IndexRepresentation::NativeFrame
    }

    async fn open(&mut self, server: &ServerStub) -> RemoteObservation {
        let (destination, artifacts) = self.prepared.take().expect("prepare the iOS fixture");
        let finished = Arc::new(AtomicBool::new(false));
        let state = Arc::clone(&finished);
        let (reports, observations) = async_channel::bounded(2);
        let mailbox = TestHttpServer::with_response(move |request| {
            let path = request.path.url.as_str();
            let payload = path
                .strip_prefix("/observed-initial/")
                .or_else(|| path.strip_prefix("/observed-update/"));
            let mut response = if let Some(payload) = payload {
                let observed = hex::decode(payload)
                    .ok()
                    .and_then(|bytes| serde_json::from_slice::<Greetings>(&bytes).ok());
                if observed.is_some_and(|observed| reports.try_send(observed).is_ok()) {
                    HttpResponse::ok("recorded")
                } else {
                    HttpResponse::status(400, "Invalid observation")
                }
            } else if path == "/next" {
                let command = if state.load(Ordering::Acquire) {
                    "finish"
                } else {
                    "wait"
                };
                HttpResponse::ok(command)
            } else {
                HttpResponse::status(404, "Not found")
            };
            response.headers.push(("Connection".into(), "close".into()));
            response
        });
        let address = mailbox.url("");
        let endpoint = server.endpoint().to_owned();
        let fixture = artifacts.stage(endpoint, address).await;
        let root = fixture.path();
        let result = root.join("Render.xcresult");
        let simulator = Simulator::new(self.ctx.clone(), destination.clone());
        let command = simulator.test_command(
            &root.join("FrameHost.xcodeproj"),
            "FrameHost",
            "RenderTests/RenderTests/testReceiveServerUpdate",
            &root.join("build"),
            &result,
        );
        let (done, finished_work) = async_channel::bounded::<()>(1);
        let runner = Box::pin(simulator.supervise(command, async move {
            finished_work.recv().await.map_err(TaskError::operation)?;
            Ok(())
        }));
        let session = self.session.insert(SimulatorSession {
            _mailbox: mailbox,
            observations,
            finished,
            runner: Some(runner),
            done: Some(done),
            fixture: Some(fixture),
        });
        session.observe().await
    }

    async fn observe_update(&mut self) -> RemoteObservation {
        self.session
            .as_mut()
            .expect("open iOS before observing the update")
            .observe()
            .await
    }

    async fn finish(&mut self) {
        let mut session = self.session.take().expect("open iOS before finishing");
        session.finished.store(true, Ordering::Release);
        if let Some(done) = session.done.take() {
            let _ = done.try_send(());
        }
        session
            .runner
            .take()
            .expect("keep the simulator test running after the observation")
            .await
            .expect("complete the iOS simulator test");
        if let Some(output) = std::env::var_os("EWE_HELLO_SERVER_CAPTURES") {
            let output = PathBuf::from(output);
            fs::create_dir_all(&output).expect("create the selected-window capture directory");
            let root = session
                .fixture
                .as_ref()
                .expect("the simulator fixture remains open")
                .path();
            let result = root.join("Render.xcresult");
            for (name, filter) in [
                ("server-ios-initial.png", "EweServerInitialScreen_*.png"),
                ("server-ios-updated.png", "EweServerUpdatedScreen_*.png"),
            ] {
                let directory = root.join(format!("export-{name}"));
                let attachment = export_attachment(&directory, &result, filter);
                fs::copy(attachment, output.join(name)).expect("save selected-window screenshot");
            }
        }
        self._finished_fixture = session.fixture.take();
    }

    async fn abort(mut self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let Some(mut session) = self.session.take() else {
            return Ok(());
        };
        if let Some(fixture) = session.fixture.as_mut() {
            fixture.preserve();
        }
        if let Some(runner) = session.runner.take() {
            self.ctx.cancellation().cancel();
            match runner.await {
                Ok(()) | Err(TaskError::Cancelled) => {}
                Err(error) => return Err(error.into()),
            }
        }
        Ok(())
    }
}

impl SimulatorSession {
    async fn observe(&mut self) -> RemoteObservation {
        let runner = self.runner.as_mut().expect("run the iOS simulator test");
        let observations = &self.observations;
        let outcome = futures_lite::future::race(async { Ok(observations.recv().await) }, async {
            Err(runner.as_mut().await)
        })
        .await;
        let observed = match outcome {
            Ok(observed) => observed.expect("receive the iOS greeting"),
            Err(status) => {
                self.runner = None;
                status.expect("complete the iOS simulator test");
                panic!("the iOS runner exited before observing the greeting");
            }
        };
        // XCTest keeps a concrete window element. Its identifier can be absent.
        let session = format!(
            "{:?}:{:?}",
            observed.window_identifier, observed.window_bounds
        );
        RemoteObservation {
            local_text: observed.local_text,
            server_text: observed.server_text,
            local_top: observed.local_top,
            server_top: observed.server_top,
            session,
        }
    }
}

fn task_context() -> TaskContext {
    let root = Ctx::host();
    host_env::install(&root, host_env::system).expect("install native task effects");
    root.store(TaskEnv::native(&root));
    root.store(NativeBuildEnv::from_workspace());
    TaskContext::new(root)
}
