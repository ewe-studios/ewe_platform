//! Observe and drive the greeting form on the iPhone simulator.

use std::{
    fs,
    path::{Path, PathBuf},
};

use foundation_context::Ctx;
use foundation_core::env as host_env;
use foundation_tasks::{TaskContext, TaskEnv};
use foundation_ui_native::tasks::{
    device::ios::{self, Simulator},
    fixture::FixtureTarget,
    NativeBuildEnv,
};
use foundation_ui_native::test_infrastructure::ios::{Mailbox, TestSession};
use foundation_ui_native::test_infrastructure::ServerStub;

use crate::infra::shared::mobile;
use crate::{
    app,
    protocol::{BorderState, FormObservation, GreetingProtocol},
    spec::{PreparationError, PrepareGreeting},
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
        self.artifacts = Some(mobile::prepare(&self.ctx, FixtureTarget::Ios).await?);
        Ok(())
    }

    async fn finish(&mut self) {
        let Some(session) = self.session.take() else {
            return;
        };
        session
            .test
            .finish()
            .await
            .expect("finish the greeting test");
        if let Some(directory) = std::env::var_os("EWE_GREETING_CAPTURES").map(PathBuf::from) {
            let developer = std::env::var_os("DEVELOPER_DIR")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("/Applications/Xcode.app/Contents/Developer"));
            ios::export_attachments(
                &directory.join("ios"),
                &session.result,
                "EweGreeting*",
                Some(&developer),
            )
            .expect("export greeting captures");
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

        let mailbox = Mailbox::default();
        let address = mailbox.address();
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
        self.session = Some(IosSession {
            test: mailbox.start(simulator, command),
            _server: server,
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
            .test
            .request(command)
            .await
            .expect("receive the simulator observation")
            .into_form()
    }
}

struct IosSession {
    test: TestSession<IosObservation>,
    _server: ServerStub,
    result: PathBuf,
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
    ios::stage_application(ios::SimulatorApplication {
        workspace,
        artifacts,
        root: &root,
        core_source: "EweGreetingCore.swift",
        framework: "EweCoreFFI.xcframework",
    })
    .expect("stage the greeting package and simulator framework");
    ios::stage_project(
        &root,
        &[
            (
                "theme.json",
                app::theme::greeting_theme().native_manifest().as_bytes(),
            ),
            ("App.swift", include_bytes!("../../app/ios/App.swift")),
            (
                "RenderTests.swift",
                include_bytes!("../../ios/RenderTests.swift"),
            ),
            (
                "GreetingHost.xcodeproj/xcshareddata/xcschemes/GreetingHost.xcscheme",
                include_bytes!("../../ios/GreetingHost.xcscheme"),
            ),
            (
                "GreetingHost.xcodeproj/project.pbxproj",
                include_bytes!("../../ios/project.pbxproj"),
            ),
        ],
    )
    .expect("stage greeting sources and project");
    root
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
    app::server::register_index(&server, "bundle.tools.js");
    let (_, actions) = app::application::action_registry();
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
