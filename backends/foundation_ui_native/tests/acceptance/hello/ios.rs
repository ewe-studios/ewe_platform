//! Observe the shared frame in an iOS simulator through `XCTest`.

use std::{
    fs::{self, File},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
};

use super::{HelloObservation, HelloProtocol, RemoteHelloProtocol, RemoteObservation};
use foundation_testing::http::{HttpResponse, TestHttpServer};

pub(super) struct IosDriver {
    destination: String,
}

impl IosDriver {
    pub(super) fn new() -> Self {
        let destination = std::env::var("EWE_IOS_DESTINATION")
            .unwrap_or_else(|_| "platform=iOS Simulator,name=iPhone 17e".to_owned());
        Self { destination }
    }
}

impl HelloProtocol for IosDriver {
    async fn open_and_observe(&mut self, _frames: &[u8]) -> HelloObservation {
        let destination = self.destination.clone();
        blocking::unblock(move || {
            let fixture = prepare_fixture("", "http://127.0.0.1:0/");
            let observation = observe_simulator(fixture.path(), &destination);
            fixture.close().expect("remove the local iOS fixture");
            observation
        })
        .await
    }
}

fn prepare_fixture(endpoint: &str, mailbox: &str) -> tempfile::TempDir {
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let artefacts = workspace.join(".artefacts/hello");
    fs::create_dir_all(&artefacts).expect("create the Hello artefact directory");
    let fixture = tempfile::Builder::new()
        .prefix("ios-frame-host-")
        .tempdir_in(artefacts)
        .expect("create the iOS fixture in the worktree");
    let root = fixture.path();
    prepare_application(&workspace, root);
    let project = root.join("FrameHost.xcodeproj");
    let schemes = project.join("xcshareddata/xcschemes");
    fs::create_dir_all(&schemes).expect("create the project schemes directory");
    fs::write(
        schemes.join("FrameHost.xcscheme"),
        include_bytes!("ios/FrameHost.xcscheme"),
    )
    .expect("write the fixture scheme");
    fs::write(
        project.join("project.pbxproj"),
        include_bytes!("ios/project.pbxproj"),
    )
    .expect("write the fixture project");
    fs::write(root.join("App.swift"), include_bytes!("app/ios/App.swift"))
        .expect("write the fixture app");
    let test = include_str!("ios/RenderTests.swift")
        .replace("__HELLO_ENDPOINT__", endpoint)
        .replace("__HELLO_MAILBOX__", mailbox);
    fs::write(root.join("RenderTests.swift"), test).expect("write the fixture UI test");
    fixture
}

fn prepare_application(workspace: &Path, root: &Path) {
    let artifacts = std::env::var_os("EWE_HELLO_IOS_ARTIFACTS").map_or_else(
        || workspace.join(".artefacts/hello/ios-application"),
        PathBuf::from,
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
    .expect("prepare the application bindings with app/ios/prepare.sh");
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
        .expect("prepare the simulator framework with app/ios/prepare.sh");
    let status = Command::new("/bin/ln")
        .arg("-s")
        .arg(framework)
        .arg(package.join(".build-inputs/EweCoreFFI.xcframework"))
        .status()
        .expect("link the prepared simulator framework");
    assert!(
        status.success(),
        "link the prepared simulator framework: {status}"
    );
    fs::write(
        root.join("theme.json"),
        super::shared::hello_theme().native_manifest(),
    )
    .expect("write the shared native theme");
}

fn simulator_test(root: &Path, destination: &str, test: &str) -> Command {
    let mut command = Command::new("xcodebuild");
    command
        .args(["-quiet", "-project"])
        .arg(root.join("FrameHost.xcodeproj"))
        .args(["-scheme", "FrameHost", "-destination"])
        .arg(destination)
        .arg(format!("-only-testing:RenderTests/RenderTests/{test}"))
        .args(["-parallel-testing-enabled", "NO", "-derivedDataPath"])
        .arg(root.join("build"));
    command
}

fn observe_simulator(root: &Path, destination: &str) -> HelloObservation {
    let result = root.join("Render.xcresult");
    let status = simulator_test(root, destination, "testObserveRenderedText")
        .arg("-resultBundlePath")
        .arg(&result)
        .args(["CODE_SIGN_IDENTITY=-", "test"])
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status()
        .expect("start Xcode and the simulator test");
    assert!(
        status.success(),
        "the simulator observation failed: {status}"
    );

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

    HelloObservation {
        text: fs::read_to_string(observation).expect("read the visible text"),
        native_window: false,
    }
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
        panic!("expected one rendered text attachment, got {exported:?}");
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

const BUNDLE: &str = "io.ewe.test.FrameHost";

#[derive(Default)]
pub(super) struct RemoteIosDriver {
    session: Option<SimulatorSession>,
}

struct SimulatorSession {
    _mailbox: TestHttpServer,
    observations: async_channel::Receiver<Greetings>,
    finished: Arc<AtomicBool>,
    runner: Option<blocking::Task<()>>,
    destination: String,
}

impl Drop for SimulatorSession {
    fn drop(&mut self) {
        self.finished.store(true, Ordering::Release);
    }
}

impl RemoteHelloProtocol for RemoteIosDriver {
    async fn open(&mut self, endpoint: &str) -> RemoteObservation {
        let destination = std::env::var("EWE_IOS_DESTINATION")
            .expect("set EWE_IOS_DESTINATION to a simulator destination with an id");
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
        let endpoint = endpoint.to_owned();
        let test_destination = destination.clone();
        let runner =
            blocking::unblock(move || run_simulator(&test_destination, &endpoint, &address));
        let session = self.session.insert(SimulatorSession {
            _mailbox: mailbox,
            observations,
            finished,
            runner: Some(runner),
            destination,
        });
        session.observe("initial").await
    }

    async fn observe_update(&mut self) -> RemoteObservation {
        self.session
            .as_mut()
            .expect("open iOS before observing the update")
            .observe("updated")
            .await
    }

    async fn finish(&mut self) {
        let mut session = self.session.take().expect("open iOS before finishing");
        session.finished.store(true, Ordering::Release);
        session.runner.take().expect("run the iOS test once").await;
    }
}

impl SimulatorSession {
    async fn observe(&mut self, phase: &str) -> RemoteObservation {
        let runner = self.runner.as_mut().expect("start the iOS runner");
        let observed = futures_lite::future::race(
            async {
                self.observations
                    .recv()
                    .await
                    .expect("receive the iOS greeting")
            },
            async {
                runner.await;
                panic!("the iOS runner exited before observing the greeting");
            },
        )
        .await;
        let id = self
            .destination
            .split(',')
            .find_map(|part| part.trim().strip_prefix("id="))
            .expect("include the simulator id")
            .to_owned();
        let capture = std::env::var_os("EWE_HELLO_SERVER_CAPTURES")
            .map(|base| std::path::PathBuf::from(base).join(format!("server-ios-{phase}.png")));
        let process = blocking::unblock(move || {
            let output = Command::new("xcrun")
                .args(["simctl", "spawn", &id, "launchctl", "list"])
                .output()
                .expect("query the iOS processes");
            assert!(
                output.status.success(),
                "query simulator launch services: {output:?}"
            );
            let report = String::from_utf8(output.stdout).expect("read the simulator process list");
            let service = format!("UIKitApplication:{BUNDLE}[");
            let entry = report
                .lines()
                .find(|line| line.contains(&service))
                .unwrap_or_else(|| panic!("find the visible Hello application in {report}"));
            if let Some(path) = capture {
                let status = Command::new("xcrun")
                    .args(["simctl", "io", &id, "screenshot"])
                    .arg(path)
                    .status()
                    .expect("capture the iOS simulator");
                assert!(status.success(), "capture the iOS server screenshot");
            }
            entry
                .split_whitespace()
                .next()
                .expect("read the Hello process identifier")
                .to_owned()
        })
        .await;
        // XCTest keeps a concrete window element. Its identifier can be absent.
        let session = format!(
            "{process}:{:?}:{:?}",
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

fn run_simulator(destination: &str, endpoint: &str, mailbox: &str) {
    let fixture = prepare_fixture(endpoint, mailbox);
    let root = fixture.path();
    let log_path = root.join("xcodebuild.log");
    let log = File::create(&log_path).expect("create the iOS UI test log");
    let status = simulator_test(root, destination, "testReceiveServerUpdate")
        .args(["CODE_SIGN_IDENTITY=-", "test"])
        .stdout(Stdio::from(log.try_clone().expect("copy the log handle")))
        .stderr(Stdio::from(log))
        .status()
        .expect("run the iOS simulator UI test");
    assert!(
        status.success(),
        "iOS simulator UI test failed: {status}\n{}",
        fs::read_to_string(log_path).unwrap_or_default()
    );
}
